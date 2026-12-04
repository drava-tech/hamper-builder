"use client";

import dynamic from "next/dynamic";
import { useEffect, useState, type ComponentProps } from "react";
import { photoCanvas, type HamperCanvas } from "@/lib/hamper-canvas";

const loading = <p className="text-sm text-(--color-muted)">Loading editor…</p>;

// Konva draws to a real <canvas>, so the editor only ever renders in the browser.
export const CanvasEditor = dynamic(() => import("./canvas-stage"), {
  ssr: false,
  loading: () => loading,
});

/**
 * The editor for a hamper whose image is an uploaded photo with no design
 * yet: it starts with that photo on the page (its size is read first, so
 * all of it fits). With no `photo`, it starts from `initial`.
 */
export function CanvasEditorFromPhoto({
  photo,
  initial,
  ...props
}: ComponentProps<typeof CanvasEditor> & { photo: string | null }) {
  const [start, setStart] = useState<HamperCanvas | null>(photo ? null : initial);

  useEffect(() => {
    if (!photo) return;
    let live = true;
    const img = new Image();
    img.crossOrigin = "anonymous";
    img.onload = () => live && setStart(photoCanvas(photo, img.naturalWidth, img.naturalHeight));
    img.onerror = () => live && setStart(initial);
    img.src = photo;
    return () => {
      live = false;
    };
  }, [photo, initial]);

  return start ? <CanvasEditor {...props} initial={start} /> : loading;
}
