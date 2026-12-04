//! `/hampers/H128/image`: the hamper's picture in the studio (port of
//! `hampers/[code]/image/*`). Saving stores the design and the PNG drawn
//! from it, which becomes the hamper's image. A photo can also be uploaded
//! as the image straight from the hamper's page.

use super::hamper_href;
use crate::data::use_catalog;
use crate::db::{self, PHOTOS, Q, me};
use crate::photos;
use crate::studio::{PickerProduct, SaveFn, Studio, StudioConfig, load_image, uuid};
use futures::FutureExt;
use lattice_core::canvas::{Base, Canvas, Fit, Image, Layer, Shape, empty_canvas, parse_canvas};
use lattice_core::records::Hamper;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_params_map;
use serde::Deserialize;
use serde_json::json;
use std::rc::Rc;

/// "…/object/public/product-images/hampers/x/y.png?v=1" → "hampers/x/y.png".
fn storage_path_of(url: &str) -> Option<String> {
    url.split(&format!("/{PHOTOS}/")).nth(1).map(|p| p.split('?').next().unwrap_or(p).to_string())
}

async fn save_hamper_canvas(id: String, code: String, canvas: Canvas, png: Option<Vec<u8>>) -> Result<(), String> {
    let png = png.filter(|p| !p.is_empty()).ok_or("The image could not be rendered.")?;
    if !canvas.valid() {
        return Err("Invalid design.".into());
    }
    let path = format!("hampers/{id}/cover-{}.png", js_sys::Date::now() as u64);
    let url =
        db::upload(PHOTOS, &path, &png, "image/png", true).await.map_err(|e| format!("Storage upload failed: {e}"))?;
    #[derive(Deserialize)]
    struct Before {
        image_url: Option<String>,
    }
    let before = Q::from("hampers").select("image_url").eq("id", &id).one::<Before>().await.ok().flatten();
    let updated =
        Q::from("hampers").eq("id", &id).update(&json!({ "canvas": canvas, "image_url": url }), Some("id")).await;
    let ok = updated.as_ref().is_ok_and(|v| v.as_array().is_some_and(|a| !a.is_empty()));
    if !ok {
        let _ = db::remove_files(&[path]).await;
        return Err(updated
            .err()
            .map_or_else(|| "You don't have permission to edit this hamper.".into(), |e| e.to_string()));
    }
    // The previous PNG goes, if it was one of this hamper's own.
    if let Some(old) = before
        .and_then(|b| b.image_url)
        .as_deref()
        .and_then(storage_path_of)
        .filter(|p| p.starts_with(&format!("hampers/{id}/")))
    {
        let _ = db::remove_files(&[old]).await;
    }
    db::cache_drop(&["hampers", &format!("hamper:{code}"), "quote_options"]).await;
    Ok(())
}

/// A photo chosen on the hamper's page becomes its image as it is (resized
/// if it is a large camera photo). Any old design goes, so the studio starts
/// from the photo rather than drawing the old design over it.
async fn upload_hamper_photo(id: String, code: String, file: web_sys::File) -> Result<String, String> {
    if !file.type_().starts_with("image/") {
        return Err("That file is not an image.".into());
    }
    let (bytes, mime, ext) = photos::optimize(&file).await.map_err(|e| e.to_string())?;
    let path = format!("hampers/{id}/photo-{}.{ext}", js_sys::Date::now() as u64);
    let url = db::upload(PHOTOS, &path, &bytes, &mime, true).await.map_err(|e| format!("Upload failed: {e}"))?;
    let updated =
        Q::from("hampers").eq("id", &id).update(&json!({ "image_url": url, "canvas": null }), Some("id")).await;
    if !updated.as_ref().is_ok_and(|v| v.as_array().is_some_and(|a| !a.is_empty())) {
        let _ = db::remove_files(&[path]).await;
        return Err(updated
            .err()
            .map_or_else(|| "You don't have permission to edit this hamper.".into(), |e| e.to_string()));
    }
    db::cache_drop(&["hampers", "dashboard", &format!("hamper:{code}"), "quote_options"]).await;
    Ok(url)
}

/// The empty picture box on a hamper's page: click to upload a photo.
#[component]
pub fn UploadHamperPhoto(id: String, code: String, on_done: impl Fn(String) + Copy + 'static) -> impl IntoView {
    let busy = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let (id, code) = (StoredValue::new(id), StoredValue::new(code));
    let picked = move |e: leptos::ev::Event| {
        use wasm_bindgen::JsCast;
        let input = e.target().and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok());
        let Some(file) = input.as_ref().and_then(|i| i.files()).and_then(|f| f.get(0)) else { return };
        if let Some(i) = input {
            i.set_value("");
        }
        busy.set(true);
        error.set(None);
        spawn_local(async move {
            let res = upload_hamper_photo(id.get_value(), code.get_value(), file).await;
            busy.set(false);
            match res {
                Ok(url) => on_done(url),
                Err(e) => error.set(Some(e)),
            }
        });
    };
    view! {
        <div class="w-32 shrink-0">
            <label
                title="Upload a photo of this hamper"
                class="flex h-32 w-32 cursor-pointer flex-col items-center justify-center gap-1 rounded-lg border-2 border-dashed border-slate-300 bg-slate-50 text-center text-xs font-medium text-(--color-muted) hover:border-(--color-brand) hover:text-(--color-brand)"
                class=("pointer-events-none", busy)
                class=("opacity-60", busy)
            >
                <svg aria-hidden="true" viewBox="0 0 24 24" class="h-6 w-6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M12 16V4m0 0l-4 4m4-4l4 4M4 16v4h16v-4" />
                </svg>
                {move || if busy.get() { "Uploading…" } else { "Upload photo" }}
                <input type="file" accept="image/*" class="sr-only" disabled=busy on:change=picked />
            </label>
            {move || error.get().map(|e| view! { <p role="alert" class="mt-1 text-xs text-red-700">{e}</p> })}
        </div>
    }
}

/// The studio's starting page for a hamper with an uploaded photo but no
/// design yet: the photo, all of it, centred on a blank page.
async fn canvas_from_photo(url: &str) -> Canvas {
    let mut c = empty_canvas();
    let Ok(img) = load_image(url).await else { return c };
    let (nw, nh) = (f64::from(img.natural_width()).max(1.0), f64::from(img.natural_height()).max(1.0));
    let k = (c.width / nw).min(c.height / nh);
    let (w, h) = (nw * k, nh * k);
    c.layers.push(Layer {
        base: Base { name: Some("Photo".into()), ..Base::at(uuid(), (c.width - w) / 2.0, (c.height - h) / 2.0) },
        shape: Shape::Image(Image { product_id: None, url: url.into(), width: w, height: h, fit: Fit::Stretch }),
    });
    c
}

#[derive(Clone)]
struct Loaded {
    hamper: Hamper,
    product_ids: Vec<String>,
    initial: Canvas,
}

#[component]
pub fn HamperImage() -> impl IntoView {
    if !me().role.can_manage() {
        return view! { <div class="card p-6 text-sm text-(--color-muted)">"Only a manager or admin can design hamper images."</div> }.into_any();
    }
    let params = use_params_map();
    let code = params.with_untracked(|p| {
        p.get("code").map(|c| js_sys::decode_uri_component(&c).map(String::from).unwrap_or(c)).unwrap_or_default()
    });
    let loaded = RwSignal::new(None::<Result<Loaded, String>>);
    let catalog = use_catalog();
    {
        let code = code.clone();
        spawn_local(async move {
            let res: Result<Loaded, String> = async {
                let hamper = Q::from("hampers")
                    .select("*")
                    .eq("code", &code)
                    .null("deleted_at")
                    .one::<Hamper>()
                    .await
                    .map_err(|e| e.to_string())?
                    .ok_or("No such hamper.")?;
                #[derive(Deserialize)]
                struct Item {
                    product_id: Option<String>,
                }
                let items: Vec<Item> = Q::from("hamper_items")
                    .select("product_id")
                    .eq("hamper_id", &hamper.id)
                    .rows()
                    .await
                    .map_err(|e| e.to_string())?;
                let mut product_ids: Vec<String> = Vec::new();
                for p in items.into_iter().filter_map(|i| i.product_id) {
                    if !product_ids.contains(&p) {
                        product_ids.push(p);
                    }
                }
                let initial = match (&hamper.canvas, &hamper.image_url) {
                    (Some(c), _) => parse_canvas(c),
                    (None, Some(url)) => canvas_from_photo(url).await,
                    (None, None) => empty_canvas(),
                };
                Ok(Loaded { hamper, product_ids, initial })
            }
            .await;
            loaded.set(Some(res));
        });
    }
    // Mounted once, when the hamper and the catalogue are both in.
    let ready = RwSignal::new_local(None::<StudioConfig>);
    Effect::new(move |_| {
        if ready.with_untracked(Option::is_some) {
            return;
        }
        let (Some(Ok(l)), Some(products)) = (loaded.get(), catalog.data.get()) else { return };
        let h = l.hamper;
        let (id, code) = (h.id.clone(), h.code.clone());
        let on_save: SaveFn =
            Rc::new(move |canvas, png| save_hamper_canvas(id.clone(), code.clone(), canvas, png).boxed_local());
        ready.set(Some(StudioConfig {
            title: h.name.clone(),
            subtitle: h.code.clone(),
            back_href: format!("{}/edit", hamper_href(&h.code)),
            download_name: h.code.clone(),
            initial: l.initial,
            products: products
                .into_iter()
                .map(|p| PickerProduct { id: p.id, code: p.code, name: p.name, image_url: p.image_url })
                .collect(),
            hamper_product_ids: l.product_ids,
            on_save,
            save_image: true,
            saved_message: "Saved. The hamper image is updated.".into(),
            upload_folder: format!("hampers/{}", h.id),
            pages: Vec::new(),
            page_id: None,
        }));
    });
    view! {
        <Show
            when=move || ready.with(Option::is_some)
            fallback=move || match loaded.get() {
                Some(Err(e)) => view! { <div class="card p-6 text-sm text-red-800">{e}</div> }.into_any(),
                _ => view! { <div class="card h-96 animate-pulse bg-white/60"></div> }.into_any(),
            }
        >
            {move || ready.get_untracked().map(|config| view! { <Studio config=config /> })}
        </Show>
    }
    .into_any()
}
