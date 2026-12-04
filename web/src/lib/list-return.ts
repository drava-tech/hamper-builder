/**
 * Where a save or delete lands: the list as it was left (a submitted
 * `return_to`, filters kept), but only ever that list, never another site.
 * The "moved to Bin" banner is set for a delete and dropped otherwise.
 */
export function listReturn(kind: "products" | "hampers", value: unknown, deleted = false) {
  const url = new URL(String(value ?? ""), "http://x");
  const params = url.origin === "http://x" && url.pathname === `/${kind}` ? url.searchParams : new URLSearchParams();
  if (deleted) params.set("deleted", "1");
  else params.delete("deleted");
  const qs = params.toString();
  return `/${kind}${qs ? `?${qs}` : ""}`;
}

/** A path in this app to send a save on to ("/quotes?x=1"), never another site. */
export function isAppPath(value: string): boolean {
  if (!value.startsWith("/") || value.startsWith("//") || value.startsWith("/\\")) return false;
  return new URL(value, "http://x").origin === "http://x";
}
