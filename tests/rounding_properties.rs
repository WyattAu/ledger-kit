#![allow(clippy::unwrap_used, clippy::expect_used)]
//! REQ-LK-002 property suite (ADR-0001): `div_rounded` is half-even.
//!
//! std-only LCG loop (no new deps): 500 random `(a, d > 0)` pairs over the
//! JPY integer model (0 decimal places) must satisfy
//!
//! 1. error bound: `|a − d·q| ≤ d`
//! 2. ties-even: a tie iff `(2|a| + d) mod (2d) == 0`, and then `q` is even
//! 3. `q` equals an independent integer half-even reference quotient

use decimal_money::Currency;
use ledger_kit::{div_rounded, LedgerError, MonetaryAmount};

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0
    }
}

/// JPY has 0 decimal places — the integer model, one unit = one yen.
fn yen(units: i64) -> MonetaryAmount {
    MonetaryAmount::new(units, Currency::JPY)
}

/// Independent reference: integer half-even quotient of `a / d` (d > 0),
/// symmetric in the sign of `a`. Returned in i128 to compare against.
fn ref_half_even(a: i64, d: i64) -> i128 {
    let neg = a < 0;
    let a = (a as i128).abs();
    let d = d as i128;
    let base = a / d;
    let r = a % d;
    let q = if r * 2 > d || (r * 2 == d && base % 2 == 1) {
        base + 1
    } else {
        base
    };
    if neg {
        -q
    } else {
        q
    }
}

#[test]
fn div_rounded_half_even_properties() {
    let mut rng = Lcg(0x5EED_600D_2026_1234);
    for case in 0..500_u32 {
        let d = (rng.next() % 1_000 + 1) as i64; // divisor in 1..=1000
        let a = ((rng.next() as i128 % 4_000_000_000_000)
            * if rng.next() % 2 == 0 { 1 } else { -1 }) as i64;

        let q = match div_rounded(&yen(a), d) {
            Ok(q) => q,
            Err(LedgerError::InvalidPosting { reason }) => {
                panic!("case {case}: valid input rejected: {reason}")
            }
            Err(e) => panic!("case {case}: unexpected error: {e}"),
        };
        let qi: i64 = q
            .amount
            .to_string()
            .parse()
            .unwrap_or_else(|e| panic!("case {case}: quotient not integral: {e}"));

        // 1. error bound |a - d*q| <= d
        let err = (a as i128 - d as i128 * qi as i128).abs();
        assert!(
            err <= d as i128,
            "case {case}: {a}/{d} -> {qi} breaks |a-d*q|={err} <= {d}"
        );

        // 2. ties-even: tie iff (2|a|+d) mod (2d) == 0, then q must be even
        let tie = (2 * (a.abs() as i128) + d as i128) % (2 * d as i128) == 0;
        if tie {
            assert_eq!(qi % 2, 0, "case {case}: {a}/{d} -> {qi} broke a tie to odd");
        }

        // 3. matches the independent integer reference
        assert_eq!(
            qi as i128,
            ref_half_even(a, d),
            "case {case}: {a}/{d} -> {qi} != reference {}",
            ref_half_even(a, d)
        );
    }
}
