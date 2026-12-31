//! Rounding for money division — the crate's one sanctioned rounding mode.
//!
//! REQ-LK-002 (docs/adr/0001-rounding-mode.md): division of a
//! [`MonetaryAmount`] rounds **half-even** (bankers' rounding). On
//! high-volume symmetric flows half-up drifts balances upward; truncation
//! silently destroys units; floor biases against the holder. Half-even is
//! unbiased on symmetric inputs and matches IEEE-754 default rounding.

use decimal_money::rounding::RoundingPolicy;

use crate::error::LedgerError;
use crate::MonetaryAmount;

/// Divide an amount by `divisor`, rounding half-even to the currency's
/// decimal places (REQ-LK-002, ADR-0001).
///
/// `10.01 / 2 = 5.005` → `5.00` (ties go to the even cent), `10.03 / 2 =
/// 5.015` → `5.02`. Negative amounts round symmetrically: `-2.5 → -2`.
/// The sum of `divisor` equal divisions never mints or destroys units
/// beyond the half-even guarantee.
///
/// # Errors
///
/// [`LedgerError::InvalidPosting`] when `divisor <= 0` — a non-positive
/// divisor has no ledger meaning and would silently truncate.
#[must_use = "division does not mutate; the rounded quotient is returned"]
pub fn div_rounded(amount: &MonetaryAmount, divisor: i64) -> Result<MonetaryAmount, LedgerError> {
    if divisor <= 0 {
        return Err(LedgerError::InvalidPosting {
            reason: format!("divisor must be strictly positive, got {divisor}"),
        });
    }
    let raw = MonetaryAmount::new(
        amount.amount / MonetaryAmount::new(divisor, amount.currency).amount,
        amount.currency,
    );
    Ok(raw.round_to_with_policy(amount.currency.decimal_places(), RoundingPolicy::HalfEven))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use crate::posting::amount;
    use decimal_money::Currency;

    /// JPY has 0 decimal places — the integer model, so ties are exact.
    fn yen(units: i64) -> MonetaryAmount {
        MonetaryAmount::new(units, Currency::JPY)
    }

    #[test]
    fn ties_round_to_even() {
        // 2.5 → 2 (even), 3.5 → 4, 1.5 → 2, 0.5 → 0
        assert_eq!(div_rounded(&yen(5), 2).unwrap(), yen(2));
        assert_eq!(div_rounded(&yen(7), 2).unwrap(), yen(4));
        assert_eq!(div_rounded(&yen(3), 2).unwrap(), yen(2));
        assert_eq!(div_rounded(&yen(1), 2).unwrap(), yen(0));
        // Exact division is untouched.
        assert_eq!(div_rounded(&yen(4), 2).unwrap(), yen(2));
        assert_eq!(div_rounded(&yen(9), 3).unwrap(), yen(3));
    }

    #[test]
    fn negatives_are_symmetric() {
        assert_eq!(div_rounded(&yen(-5), 2).unwrap(), yen(-2));
        assert_eq!(div_rounded(&yen(-7), 2).unwrap(), yen(-4));
        assert_eq!(div_rounded(&yen(-3), 2).unwrap(), yen(-2));
        assert_eq!(div_rounded(&yen(-1), 2).unwrap(), yen(0));
        assert_eq!(div_rounded(&yen(-4), 2).unwrap(), yen(-2));
    }

    #[test]
    fn rounds_at_currency_decimal_places() {
        // USD has 2 dp: 5.01 / 2 = 2.505 → 2.50 (tie to even);
        // 5.03 / 2 = 2.515 → 2.52; 5.02 / 2 = 2.51 (nearest, no tie).
        let usd = |s: &str| amount(s, Currency::USD).unwrap();
        assert_eq!(div_rounded(&usd("5.01"), 2).unwrap(), usd("2.50"));
        assert_eq!(div_rounded(&usd("5.03"), 2).unwrap(), usd("2.52"));
        assert_eq!(div_rounded(&usd("5.02"), 2).unwrap(), usd("2.51"));
        // Zero and negative amounts round symmetrically at 2 dp too.
        assert_eq!(div_rounded(&usd("-5.01"), 2).unwrap(), usd("-2.50"));
        assert_eq!(div_rounded(&usd("0"), 3).unwrap(), usd("0"));
    }

    #[test]
    fn non_positive_divisor_rejects() {
        for bad in [0_i64, -2] {
            let err = div_rounded(&yen(5), bad).unwrap_err();
            assert!(
                matches!(err, LedgerError::InvalidPosting { .. }),
                "{bad} should be rejected: {err}"
            );
            assert!(err.to_string().contains("strictly positive"));
        }
    }
}
