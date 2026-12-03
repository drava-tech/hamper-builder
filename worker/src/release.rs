//! "Update the app" (port of `release-actions.ts`): an admin starts
//! .github/workflows/desktop.yml, which builds the Windows app from main and
//! publishes it; installed apps then offer the update on their next launch.
//! Needs the secret GITHUB_TOKEN: a fine-grained token for the repo with
//! Actions: Read and write.

use crate::{error, is_admin};
use serde_json::{Value, json};
use worker::{Fetch, Headers, Method, Request, RequestInit, Response, Result, RouteContext};

const REPO: &str = "https://api.github.com/repos/drava-tech/hamper-builder";

async fn github(method: Method, path: &str, token: &str, body: Option<Value>) -> Result<(u16, Value)> {
    let headers = Headers::new();
    headers.set("authorization", &format!("Bearer {token}"))?;
    headers.set("accept", "application/vnd.github+json")?;
    headers.set("user-agent", "lattice-lane")?;
    let mut init = RequestInit::new();
    init.with_method(method).with_headers(headers);
    if let Some(b) = body {
        init.with_body(Some(b.to_string().into()));
    }
    let mut resp = Fetch::Request(Request::new_with_init(&format!("{REPO}{path}"), &init)?).send().await?;
    Ok((resp.status_code(), resp.json().await.unwrap_or(Value::Null)))
}

/// The admin check and the token, or the response saying why not.
async fn guard(req: &Request, ctx: &RouteContext<()>) -> Result<std::result::Result<String, Response>> {
    if !is_admin(req).await? {
        return Ok(Err(error(403, "Only an admin can publish the app.")?));
    }
    match ctx.env.secret("GITHUB_TOKEN") {
        Ok(t) => Ok(Ok(t.to_string())),
        Err(_) => Ok(Err(error(503, "GITHUB_TOKEN is not set on the Worker.")?)),
    }
}

fn runs(v: &Value) -> Vec<Value> {
    v.get("workflow_runs").and_then(Value::as_array).cloned().unwrap_or_default()
}

/// desktop.yml's run-name for a run with publish off: it builds, releases nothing.
const BUILD_ONLY: &str = "Desktop app (build only)";

fn is_release(run: &Value) -> bool {
    text(run, "display_title") != BUILD_ONLY
}

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or_default()
}

pub async fn start(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let token = match guard(&req, &ctx).await? {
        Ok(t) => t,
        Err(resp) => return Ok(resp),
    };
    // Skip the build when main hasn't moved since the last successful release.
    let (head, last) = (
        github(Method::Get, "/commits/main", &token, None).await?,
        github(Method::Get, "/actions/workflows/desktop.yml/runs?status=success&per_page=20", &token, None).await?,
    );
    let last_release = runs(&last.1).into_iter().find(is_release);
    if head.0 == 200 && last.0 == 200 && last_release.is_some_and(|r| text(&r, "head_sha") == text(&head.1, "sha")) {
        return error(409, "Nothing new to package: the app already has the latest changes.");
    }
    let (status, body) =
        github(Method::Post, "/actions/workflows/desktop.yml/dispatches", &token, Some(json!({ "ref": "main" }))).await?;
    if !(200..300).contains(&status) {
        return error(502, &format!("GitHub refused ({status}): {body}"));
    }
    Response::from_json(&json!({ "ok": true }))
}

/// One step of a run's job, as GitHub reports it.
struct Step {
    name: String,
    status: String,
    started: f64,
    finished: f64,
}

async fn steps(token: &str, run_id: i64) -> Result<Vec<Step>> {
    let (_, jobs) = github(Method::Get, &format!("/actions/runs/{run_id}/jobs"), token, None).await?;
    let ms = |v: &Value, k: &str| js_sys::Date::parse(text(v, k));
    Ok(jobs
        .pointer("/jobs/0/steps")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .map(|s| Step {
                    name: text(s, "name").to_string(),
                    status: text(s, "status").to_string(),
                    started: ms(s, "started_at"),
                    finished: ms(s, "completed_at"),
                })
                .collect()
        })
        .unwrap_or_default())
}

/// Progress of the latest release, from the steps GitHub reports finished.
/// GitHub doesn't say how far into a step a run is, so each step counts for
/// as long as it took in the last successful run: finished steps add their
/// share, and the running one adds its time so far, up to 95% of its share,
/// so the bar never runs ahead of the step actually running.
pub async fn status(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let idle = || Response::from_json(&json!({ "state": "idle", "percent": 0 }));
    let token = match guard(&req, &ctx).await? {
        Ok(t) => t,
        Err(resp) => return Ok(resp),
    };
    let (code, body) = github(Method::Get, "/actions/workflows/desktop.yml/runs?per_page=20", &token, None).await?;
    let all = runs(&body);
    let Some(run) = all.iter().find(|r| is_release(r)).filter(|_| code == 200) else { return idle() };
    let (url, created_at) = (text(run, "html_url"), text(run, "created_at"));
    if text(run, "status") == "completed" {
        let ok = text(run, "conclusion") == "success";
        return Response::from_json(&json!({
            "state": if ok { "success" } else { "failure" },
            "percent": if ok { 100 } else { 0 },
            "url": url, "created_at": created_at,
        }));
    }
    let id = |r: &Value| r.get("id").and_then(Value::as_i64).unwrap_or_default();
    let now = steps(&token, id(run)).await?;
    let step = now.iter().find(|s| s.status == "in_progress").map(|s| s.name.clone());
    if text(run, "status") == "queued" || now.is_empty() {
        return Response::from_json(&json!({
            "state": "running", "percent": 0, "step": step, "url": url, "created_at": created_at,
        }));
    }

    // Seconds each step took last time (a build-only run times the same steps).
    let last = all.iter().find(|r| id(r) != id(run) && text(r, "conclusion") == "success");
    let before = match last {
        Some(r) => steps(&token, id(r)).await?,
        None => Vec::new(),
    };
    let took = |name: &str| {
        before
            .iter()
            .find(|s| s.name == name && s.finished > s.started)
            .map_or(20.0, |s| ((s.finished - s.started) / 1000.0).max(1.0))
    };
    // The steps to come: last run's list, else this run's.
    let plan: Vec<&str> = if before.is_empty() { now.iter() } else { before.iter() }.map(|s| s.name.as_str()).collect();
    let total: f64 = plan.iter().map(|n| took(n)).sum();
    let done: f64 = plan.iter().filter(|n| now.iter().any(|s| s.name == **n && s.status == "completed")).map(|n| took(n)).sum();
    let running = now
        .iter()
        .find(|s| s.status == "in_progress")
        .map_or(0.0, |s| ((js_sys::Date::now() - s.started) / 1000.0).clamp(0.0, took(&s.name) * 0.95));
    let percent = ((done + running) / total * 100.0).floor().clamp(1.0, 99.0);
    Response::from_json(&json!({
        "state": "running", "percent": percent, "step": step, "url": url, "created_at": created_at,
    }))
}
