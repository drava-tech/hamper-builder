"use client";

import { formatMoney, formatPct, round2, type HamperPricing } from "@/lib/pricing";
import { Cell } from "./controls";

const tone = (v: number | null) => (v === null ? undefined : v < 0 ? "bad" : "good");

/**
 * One strip between the hamper details and the products, so the numbers
 * that move while you edit lines stay on screen. Everything here is worked
 * out from the lines: Hamper SP is Total SP rounded up to the next ₹50, and
 * there is no discount, target or hand-set catalogue price any more.
 */
export function HamperPricingStrip({ totals }: { totals: HamperPricing }) {
  return (
    <section className="card p-4">
      <div className="flex flex-wrap items-end gap-x-6 gap-y-3">
        <Cell label="Total cost" value={formatMoney(totals.totalCp)} />
        <Cell label="Total SP" value={formatMoney(totals.baseSp)} />
        <Cell label="Hamper SP" value={formatMoney(totals.hamperSp)} strong />
        <Cell label="Variance" value={formatMoney(totals.variance)} />
        <Cell label="Items" value={String(round2(totals.numberOfItems))} />
        <Cell label="Gross profit" value={formatMoney(totals.grossProfit)} tone={tone(totals.grossProfit)} />
        <Cell
          label="Final margin"
          value={totals.finalMargin === null ? "—" : formatPct(totals.finalMargin)}
          tone={tone(totals.finalMargin)}
          strong
        />
      </div>
    </section>
  );
}
