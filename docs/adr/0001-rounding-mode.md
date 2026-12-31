# ADR 0001: Rounding mode for money division is half-even (bankers')

- **Status:** DECIDED (2026-12-31)
- **Decides:** REQ-LK-002 (ledger-kit decision tables, §3 Rounding mode) — was OPEN (bankers vs floor)
- **Implemented by:** `ledger_kit::rounding::div_rounded` (src/rounding.rs)

## Context

Splitting or dividing a `MonetaryAmount` (decimal-money `CurrencyAmount`)
by an integer divisor needs a rounding mode: the exact quotient usually
falls below the currency's decimal precision. Without a decided mode the
REQ-LK-002 freeze is blocked ("TBD — bankers vs floor"), and every future
split path would pick its own mode.

## Decision

**Half-even (bankers' rounding)** is the crate's sanctioned rounding mode:
quotients round to nearest; exact ties go to the value with an even last
digit. `2.5 → 2`, `3.5 → 4`, `0.5 → 0`; negatives are symmetric (`-2.5 →
-2`). Exposed as:

```rust
pub fn div_rounded(amount: &MonetaryAmount, divisor: i64)
    -> Result<MonetaryAmount, LedgerError>
```

`divisor <= 0` is rejected (`LedgerError::InvalidPosting`).

## Rationale

- **Unbiased on symmetric flows.** Half-up drifts balances upward over
  high-volume symmetric flows (interest accrual, per-unit splits); half-even
  rounds up and down equally often on symmetric input.
- **IEEE-aligned.** IEEE-754's default rounding is round-to-nearest-even;
  decimal arithmetic (and rust_decimal's `MidpointNearestEven`) match it.
- **Standard for money.** Bankers' rounding is the default in financial
  computation (Python `decimal`, Excel banker's, most core-banking systems).

## Alternatives rejected

| Alternative | Why rejected |
|---|---|
| Half-up (`HalfUp`) | Systematic upward bias — mints units over many symmetric divisions. |
| Truncation (toward zero) | Silent loss: `1.5 → 1` destroys half a unit every time it ties. |
| Floor (toward −∞) | Bias against the holder — every tie takes value away. |
| Ceiling (toward +∞) | Bias against the payer; the mirror image of floor. |

## Consequences

- decimal-money's `RoundingPolicy::HalfEven` (`MidpointNearestEven`) is the
  only policy ledger-kit may pass; other policies are not wired anywhere.
- Property invariant (tests/rounding_properties.rs): for all `a`, `d > 0`,
  `|a − d·q| ≤ d`, ties ((2|a|+d) mod 2d == 0) round to an even quotient,
  and `q` equals the independent integer half-even reference.
- Future split-by-N APIs must build on `div_rounded` so conservation holds
  (sum of parts equals the whole up to one rounding step).

## References

- REQ-LK-002, ledger-kit decision tables (`~/estate-expansion/reports/ledger-kit-decision-tables.md`)
- decimal-money `rounding.rs` (`RoundingPolicy::HalfEven` → `MidpointNearestEven`)
