-- Hampers sell at a computed price instead of a hand-set catalogue price.
--
--   Total SP    = every line's SP × qty, added up (base_sp)
--   Hamper SP   = Total SP rounded up to the next ₹50 (new column, hamper_sp):
--                 the price quotes, presentations and the dashboard use
--   Variance    = Hamper SP − Total SP (what the rounding added)
--   Gross profit = Total SP − Total cost, from the products' own prices
--   Final margin = Gross profit ÷ Total SP
--
-- Discount, Target SP and Final Catalogue SP are no longer used. Their columns
-- stay on hampers, and in this view, so nothing reading them breaks and no
-- data is lost. Existing quotations keep the prices they saved.
--
-- create or replace keeps every column in place; hamper_sp is appended.
-- Mirrored in crates/core/src/pricing.rs (price_hamper).

create or replace view hamper_summary with (security_invoker = on) as
select
  h.id,
  h.code,
  h.name,
  h.collection,
  h.status,
  t.number_of_items,
  t.total_cp,
  t.base_sp,
  h.discount_pct,
  t.base_sp * (1 - h.discount_pct) as sp_after_discount,
  h.target_sp,
  greatest(ceil(t.base_sp / 50) * 50, 0) - t.base_sp as variance,
  h.final_catalogue_sp,
  t.base_sp - t.total_cp as gross_profit,
  case when t.base_sp = 0 then null
       else (t.base_sp - t.total_cp) / t.base_sp
  end as final_margin,
  h.notes,
  h.created_by,
  h.created_at,
  h.updated_at,
  t.line_count,
  h.image_url,
  h.deleted_at,
  greatest(ceil(t.base_sp / 50) * 50, 0) as hamper_sp
from hampers h
join hamper_totals t on t.hamper_id = h.id
where h.deleted_at is null;
