import { formatMoney, formatPct } from "@/lib/pricing";
import type { HamperSummary } from "@/lib/types";

const tone = (v: number | null) => (v === null ? "text-(--color-ink)" : v < 0 ? "text-red-700" : "text-emerald-700");

/**
 * The builder's pricing strip as the product page's price boxes, read-only.
 * Same boxes as the desktop app: Hamper SP is Total SP rounded up to the next
 * ₹50 (hamper_summary since migration 0028); profit and margin come from the
 * products' own cost and SP, so the rounding isn't counted.
 */
export function HamperTotals({ h }: { h: HamperSummary }) {
  const boxes: [string, string, string][] = [
    ["Total cost", formatMoney(h.total_cp), "text-(--color-ink)"],
    ["Total SP", formatMoney(h.base_sp), "text-(--color-ink)"],
    ["Hamper SP", formatMoney(h.hamper_sp), "text-(--color-brand-dark)"],
    ["Variance", h.variance == null ? "—" : formatMoney(h.variance), "text-(--color-ink)"],
  ];

  return (
    <div className="card border-2 border-(--color-brand)/20 bg-linear-to-br from-white to-slate-50 p-5 shadow-md">
      <h3 className="mb-4 text-base font-bold text-(--color-ink)">Hamper pricing</h3>
      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        {boxes.map(([label, value, color]) => (
          <div key={label} className="rounded-xl border border-slate-200 bg-white p-4 shadow-sm">
            <span className="text-xs font-semibold uppercase tracking-wider text-(--color-muted)">{label}</span>
            <div className={`mt-1 font-mono text-2xl font-black ${color}`}>{value}</div>
          </div>
        ))}
      </div>
      <p className="mt-3 text-sm text-(--color-muted)">
        Gross profit{" "}
        <span className={`font-mono font-semibold ${tone(h.gross_profit)}`}>
          {h.gross_profit == null ? "—" : formatMoney(h.gross_profit)}
        </span>
        {" · "}Margin{" "}
        <span className={`font-mono font-semibold ${tone(h.final_margin)}`}>
          {h.final_margin == null ? "—" : formatPct(h.final_margin)}
        </span>
        <span className="ml-2 text-xs">
          Hamper SP is the Total SP rounded up to the next ₹50, and is the price quotes use. Variance is what the
          rounding added.
        </span>
      </p>
    </div>
  );
}
