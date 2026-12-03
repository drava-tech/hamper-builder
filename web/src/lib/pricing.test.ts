import { test } from "node:test";
import assert from "node:assert/strict";
import {
  groupByOption,
  hamperSpOf,
  priceOption,
  priceHamper,
  priceQuote,
  priceQuoteLine,
  normalizePct,
  round2,
  spAtMargin,
  marginPctOf,
} from "./pricing.ts";

// A hamper worked by hand, the way it would be on the sheet:
//
//   Dry Fruits   2 x 250 CP / 400 SP     CP 500    SP  800   counts
//   Chocolate    3 x 120 CP / 200 SP     CP 360    SP  600   counts
//   Inside Box   1 x  90 CP / 150 SP     CP  90    SP  150   does NOT count
//                                       -------   ------
//                                        CP 950    SP 1550
//
//   Total SP 1550  -> Hamper SP 1550 (already a multiple of 50), variance 0
//   gross profit   -> 1550 - 950 = 600,  margin 600 / 1550 = 38.71%
//   items counted  -> 2 + 3 = 5  (the box is cost, not an advertised item)
const LINES = [
  { qty: 2, unitCp: 250, unitSp: 400 },
  { qty: 3, unitCp: 120, unitSp: 200 },
  { qty: 1, unitCp: 90, unitSp: 150, countsAsItem: false },
];

test("hamper totals sum the line snapshots", () => {
  const p = priceHamper(LINES);
  assert.equal(p.totalCp, 950);
  assert.equal(p.baseSp, 1550);
});

test("number of items skips categories flagged as not counting", () => {
  assert.equal(priceHamper(LINES).numberOfItems, 5);
  // categoryCountsAsItem() defaults to true for unknown categories
  assert.equal(priceHamper([{ qty: 4, unitCp: 1, unitSp: 2 }]).numberOfItems, 4);
});

test("profit and margin come from the products' own prices", () => {
  const p = priceHamper(LINES);
  assert.equal(p.hamperSp, 1550);
  assert.equal(p.variance, 0);
  assert.equal(p.grossProfit, 600);
  assert.equal(round2(p.finalMargin! * 100), 38.71);
});

test("hamper SP rounds Total SP up to the next 50", () => {
  // 752 -> 800, variance 48
  const p = priceHamper([{ qty: 1, unitCp: 400, unitSp: 752 }]);
  assert.equal(p.hamperSp, 800);
  assert.equal(p.variance, 48);
  // gross profit ignores the rounding
  assert.equal(p.grossProfit, 352);
  assert.equal(hamperSpOf(1), 50);
  assert.equal(hamperSpOf(850), 850);
  assert.equal(hamperSpOf(850.0000000001), 850);
  assert.equal(hamperSpOf(850.01), 900);
});

test("an empty hamper prices at zero with no margin", () => {
  const p = priceHamper([]);
  assert.equal(p.hamperSp, 0);
  assert.equal(p.variance, 0);
  assert.equal(p.finalMargin, null);
  assert.equal(hamperSpOf(-5), 0);
});

test("quote line rate and amount", () => {
  const { finalRate, amount } = priceQuoteLine({
    qty: 10,
    cataloguePrice: 1500,
    discountPct: 0.05,
  });
  assert.equal(finalRate, 1425);
  assert.equal(amount, 14250);
});

test("a blank line discount is treated as zero", () => {
  assert.equal(priceQuoteLine({ qty: 2, cataloguePrice: 100 }).amount, 200);
});

test("combined order rolls up to a grand total", () => {
  const q = priceQuote(
    [
      { qty: 10, cataloguePrice: 1500, discountPct: 0.05 }, // 14250
      { qty: 5, cataloguePrice: 2000 }, // 10000
    ],
    {
      quoteStructure: "Combined Order",
      orderDiscount: 250,
      adj1: 500, // freight
      adj2: 0,
      gstRate: 0.18,
    },
  );
  assert.equal(q.subtotal, 24250);
  assert.equal(q.totalQty, 15);
  assert.equal(q.taxableValue, 24500); // 24250 - 250 + 500
  assert.equal(q.gstAmount, 4410);
  assert.equal(q.grandTotal, 28910);
});

test("option-style quotes have no order total", () => {
  const q = priceQuote([{ qty: 1, cataloguePrice: 1000 }], {
    quoteStructure: "Option Based",
    gstRate: 0.18,
  });
  assert.equal(q.subtotal, 1000); // lines still price individually
  assert.equal(q.taxableValue, null);
  assert.equal(q.grandTotal, null);
});

test("option-based lines group by label, each option priced on its own", () => {
  const groups = groupByOption([
    { option_label: "Option 1", qty: 10, cataloguePrice: 500 },
    { option_label: "Option 2", qty: 10, cataloguePrice: 900 },
    { option_label: " Option 1 ", qty: 10, cataloguePrice: 200 }, // same option, stray spaces
    { option_label: null, qty: 1, cataloguePrice: 50 }, // blank joins the first option
  ]);
  assert.deepEqual(groups.map((g) => [g.label, g.lines.length]), [["Option 1", 3], ["Option 2", 1]]);

  const first = priceOption(groups[0].lines, 0.18);
  assert.equal(first.subtotal, 7050);
  assert.equal(first.gstAmount, 1269);
  assert.equal(first.grandTotal, 8319);
});

test("percentages survive both spreadsheet export shapes", () => {
  assert.equal(normalizePct(0.35), 0.35); // percent-formatted cell
  assert.equal(normalizePct(35), 0.35); // exported as a whole number
  assert.equal(normalizePct("80.00%"), 0.8); // .xlsx / Sheets export of a percent cell
  assert.equal(normalizePct(""), 0);
  assert.equal(normalizePct(null), 0);
});

test("hamper line margin and price follow each other", () => {
  // 100 cost at 35% -> 153.85, rounded up to 160, as the calculator prices it.
  assert.equal(spAtMargin(100, 35), 160);
  assert.equal(spAtMargin(100, 100), null); // no finite price
  assert.equal(spAtMargin(0, 35), null); // nothing to price from
  assert.equal(marginPctOf(100, 160), 37.5);
  assert.equal(marginPctOf(100, 0), null);
});
