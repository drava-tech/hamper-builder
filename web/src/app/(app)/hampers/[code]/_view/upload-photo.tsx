"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import { Upload } from "lucide-react";
import { optimizeImageForUpload, uploadDirect } from "@/components/studio/image-utils";
import { setHamperPhoto, uploadHamperBackground } from "../image/actions";

/**
 * The empty picture box on a hamper's page: click to upload a photo, which
 * becomes the hamper's image (large camera photos are scaled down first).
 */
export function UploadHamperPhoto({ hamperId }: { hamperId: string }) {
  const router = useRouter();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function upload(file: File) {
    setBusy(true);
    setError(null);
    try {
      const up = await uploadDirect((ext) => uploadHamperBackground(hamperId, ext), await optimizeImageForUpload(file));
      if (up.error || !up.url) throw new Error(up.error ?? "Upload failed.");
      const saved = await setHamperPhoto(hamperId, up.url);
      if (saved.error) throw new Error(saved.error);
      router.refresh();
    } catch (e) {
      setError(e instanceof Error ? e.message : "Upload failed.");
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="w-32 shrink-0">
      <label
        title="Upload a photo of this hamper"
        className={`flex h-32 w-32 cursor-pointer flex-col items-center justify-center gap-1 rounded-lg border-2 border-dashed border-slate-300 bg-slate-50 text-center text-xs font-medium text-(--color-muted) hover:border-(--color-brand) hover:text-(--color-brand) ${busy ? "pointer-events-none opacity-60" : ""}`}
      >
        <Upload aria-hidden className="h-6 w-6" />
        {busy ? "Uploading…" : "Upload photo"}
        <input
          type="file"
          accept="image/*"
          className="sr-only"
          disabled={busy}
          onChange={(e) => {
            const file = e.target.files?.[0];
            e.target.value = "";
            if (file) void upload(file);
          }}
        />
      </label>
      {error && (
        <p role="alert" className="mt-1 text-xs text-red-700">
          {error}
        </p>
      )}
    </div>
  );
}
