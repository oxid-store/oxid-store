//! Card installments: the owner's table of rules (ranges of installments with the fee charged to the
//! customer) and the options it gives for an order total. The server decides every amount; the
//! client only names a number of installments, and that number must be one of the options.

use loco_rs::prelude::*;
use serde::{Deserialize, Serialize};

use crate::services::store_settings;

/// Most installments a rule can reach (the most a Visa or Mastercard allows at Asaas).
pub const MAX_INSTALLMENTS: u8 = 21;
const MAX_RULES: usize = 20;
/// Smallest installment value the owner can ask for, in cents.
const MIN_INSTALLMENT_FLOOR: i64 = 100;
const MAX_MONEY_SETTING: i64 = 100_000_000;
const MAX_QUOTE_CENTS: i64 = 100_000_000_000;

/// From `from` to `to` installments (both included) the customer pays `fee_percent` on top of the
/// order total. 0 means interest-free.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct InstallmentRule {
    pub from: u8,
    pub to: u8,
    pub fee_percent: f64,
}

/// The rules and minimums of the store.
#[derive(Clone, Debug, Default)]
pub struct InstallmentPolicy {
    pub rules: Vec<InstallmentRule>,
    pub min_installment_cents: i64,
    /// 0: no minimum order value for installments.
    pub min_order_cents: i64,
}

/// One way to pay an order in installments, with every amount worked out by the server.
#[derive(Clone, Debug, PartialEq, Serialize, schemars::JsonSchema)]
pub struct InstallmentOption {
    pub installments: u8,
    pub fee_percent: f64,
    /// What the customer pays on top of the order total.
    pub fee_cents: i64,
    /// Order total plus the fee: what is charged.
    pub total_cents: i64,
    /// Value of each installment but the last.
    pub installment_cents: i64,
    /// The last installment takes the rounding difference, so the parts add up to `total_cents`.
    pub last_installment_cents: i64,
    pub interest_free: bool,
}

/// Checks the table and returns it sorted by range, fees rounded to two decimals.
pub fn validate_rules(rules: &[InstallmentRule]) -> Result<Vec<InstallmentRule>> {
    let bad = |message: &str| Err(Error::BadRequest(message.to_string()));
    if rules.len() > MAX_RULES {
        return bad("at most 20 installment rules");
    }
    let mut sorted: Vec<InstallmentRule> = Vec::with_capacity(rules.len());
    for rule in rules {
        if rule.from < 1 || rule.to > MAX_INSTALLMENTS || rule.from > rule.to {
            return bad("installment rules go from 1 to 21 installments, with 'from' not above 'to'");
        }
        if !rule.fee_percent.is_finite() || !(0.0..=100.0).contains(&rule.fee_percent) {
            return bad("the fee of an installment rule must be between 0 and 100 percent");
        }
        if rule.from == 1 && rule.fee_percent > 0.0 {
            return bad("one installment (1x) cannot have a fee");
        }
        sorted.push(InstallmentRule {
            fee_percent: (rule.fee_percent * 100.0).round() / 100.0,
            ..rule.clone()
        });
    }
    sorted.sort_by_key(|r| r.from);
    if sorted.windows(2).any(|pair| pair[1].from <= pair[0].to) {
        return bad("installment rules cannot overlap");
    }
    Ok(sorted)
}

pub fn validate_minimums(min_installment_cents: i64, min_order_cents: i64) -> Result<()> {
    if !(MIN_INSTALLMENT_FLOOR..=MAX_MONEY_SETTING).contains(&min_installment_cents) {
        return Err(Error::BadRequest(
            "the minimum installment value must be at least 1.00 and at most 1,000,000.00".to_string(),
        ));
    }
    if !(0..=MAX_MONEY_SETTING).contains(&min_order_cents) {
        return Err(Error::BadRequest(
            "the minimum order value for installments must be between 0 and 1,000,000.00".to_string(),
        ));
    }
    Ok(())
}

fn fee_for(base_total_cents: i64, fee_percent: f64) -> i64 {
    let basis_points = (fee_percent * 100.0).round() as i128;
    ((i128::from(base_total_cents) * basis_points + 5_000) / 10_000) as i64
}

fn option_for(base_total_cents: i64, installments: u8, fee_percent: f64) -> InstallmentOption {
    let fee_cents = fee_for(base_total_cents, fee_percent);
    let total_cents = base_total_cents + fee_cents;
    let each = total_cents / i64::from(installments);
    InstallmentOption {
        installments,
        fee_percent,
        fee_cents,
        total_cents,
        installment_cents: each,
        last_installment_cents: total_cents - each * i64::from(installments - 1),
        interest_free: fee_cents == 0,
    }
}

/// The ways to pay `base_total_cents` (the order total before any fee). 1x is always there. The
/// others need a rule, an installment of at least the minimum and an order of at least the
/// minimum order value.
pub fn options(policy: &InstallmentPolicy, base_total_cents: i64) -> Vec<InstallmentOption> {
    let mut out = vec![option_for(base_total_cents, 1, 0.0)];
    if base_total_cents <= 0 || base_total_cents < policy.min_order_cents {
        return out;
    }
    for n in 2..=MAX_INSTALLMENTS {
        let Some(rule) = policy.rules.iter().find(|r| (r.from..=r.to).contains(&n)) else {
            continue;
        };
        let option = option_for(base_total_cents, n, rule.fee_percent);
        if option.installment_cents >= policy.min_installment_cents {
            out.push(option);
        }
    }
    out
}

/// The option for the number the customer chose; anything that is not an option is refused.
pub fn choose(
    policy: &InstallmentPolicy,
    base_total_cents: i64,
    installments: u8,
) -> Result<InstallmentOption> {
    options(policy, base_total_cents)
        .into_iter()
        .find(|o| o.installments == installments)
        .ok_or_else(|| {
            Error::BadRequest(format!(
                "{installments} installments is not available for this order"
            ))
        })
}

pub async fn load_policy(ctx: &AppContext) -> Result<InstallmentPolicy> {
    let settings = store_settings::get_settings(ctx).await?;
    Ok(InstallmentPolicy {
        rules: settings.installment_rules,
        min_installment_cents: i64::from(settings.min_installment_cents),
        min_order_cents: i64::from(settings.min_installments_order_cents),
    })
}

/// Options to show for an amount. The amount only serves the display: the checkout works the
/// options out again from the real order.
pub async fn quote(ctx: &AppContext, total_cents: i64) -> Result<Vec<InstallmentOption>> {
    if !(1..=MAX_QUOTE_CENTS).contains(&total_cents) {
        return Err(Error::BadRequest("total_cents is not valid".to_string()));
    }
    let supported = crate::plugins::manager::installments_supported(ctx).await?;
    Ok(options_for(&load_policy(ctx).await?, total_cents, supported))
}

/// The options when the payment plugin that takes cards may or may not split the charge. Without
/// that support only the full payment (1x) exists, whatever the owner filled in the rules.
pub fn options_for(policy: &InstallmentPolicy, base_total_cents: i64, supported: bool) -> Vec<InstallmentOption> {
    if supported {
        options(policy, base_total_cents)
    } else {
        options(&InstallmentPolicy::default(), base_total_cents)
    }
}

/// Refuses more than one installment when the plugin that will charge the order cannot split it.
pub fn ensure_supported(installments: u8, supported: bool) -> Result<()> {
    if installments > 1 && !supported {
        return Err(Error::BadRequest(
            "the payment plugin of this order does not support card installments; pay in one payment (1x)"
                .to_string(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(from: u8, to: u8, fee_percent: f64) -> InstallmentRule {
        InstallmentRule { from, to, fee_percent }
    }

    fn policy() -> InstallmentPolicy {
        InstallmentPolicy {
            rules: vec![rule(2, 6, 0.0), rule(7, 12, 10.0)],
            min_installment_cents: 500,
            min_order_cents: 0,
        }
    }

    #[test]
    fn no_rules_means_only_one_payment() {
        let none = InstallmentPolicy { min_installment_cents: 500, ..InstallmentPolicy::default() };
        let list = options(&none, 100_000);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].installments, 1);
        assert_eq!(list[0].total_cents, 100_000);
        assert!(choose(&none, 100_000, 2).is_err());
    }

    #[test]
    fn tiers_apply_their_fee() {
        let list = options(&policy(), 120_000);
        assert_eq!(list.len(), 12);
        let six = &list[5];
        assert_eq!((six.installments, six.fee_cents, six.total_cents), (6, 0, 120_000));
        assert!(six.interest_free);
        let twelve = &list[11];
        assert_eq!((twelve.installments, twelve.fee_cents, twelve.total_cents), (12, 12_000, 132_000));
        assert_eq!(twelve.installment_cents, 11_000);
        assert!(!twelve.interest_free);
    }

    #[test]
    fn the_last_installment_takes_the_rounding_difference() {
        let o = choose(&policy(), 10_000, 3).unwrap();
        assert_eq!((o.installment_cents, o.last_installment_cents), (3_333, 3_334));
        assert_eq!(o.installment_cents * 2 + o.last_installment_cents, o.total_cents);
        // fee rounds to the nearest cent
        let p = InstallmentPolicy { rules: vec![rule(2, 2, 2.99)], min_installment_cents: 100, min_order_cents: 0 };
        let o = choose(&p, 10_001, 2).unwrap();
        assert_eq!(o.fee_cents, 299);
        assert_eq!(o.installment_cents * 1 + o.last_installment_cents, 10_300);
    }

    #[test]
    fn the_minimum_installment_cuts_the_long_plans() {
        // 30.00 at 500 minimum: 6x is exactly 5.00, 7x would be below.
        let list = options(&InstallmentPolicy { rules: vec![rule(2, 12, 0.0)], min_installment_cents: 500, min_order_cents: 0 }, 3_000);
        assert_eq!(list.last().unwrap().installments, 6);
    }

    #[test]
    fn the_minimum_order_value_closes_installments() {
        let p = InstallmentPolicy { min_order_cents: 20_000, ..policy() };
        assert_eq!(options(&p, 19_999).len(), 1);
        assert!(options(&p, 20_000).len() > 1);
    }

    #[test]
    fn a_number_that_is_not_an_option_is_refused() {
        let p = policy();
        assert!(choose(&p, 120_000, 1).is_ok());
        assert!(choose(&p, 120_000, 13).is_err());
        assert!(choose(&p, 120_000, 0).is_err());
        assert!(choose(&p, 120_000, 255).is_err());
        // 2x of 6.00 is 3.00 each: below the minimum
        assert!(choose(&p, 600, 2).is_err());
    }

    #[test]
    fn without_a_plugin_that_splits_cards_only_one_payment_is_offered() {
        // The four states a store can be in all reduce to `supported` (see `any_offers_installments`).
        assert_eq!(options_for(&policy(), 120_000, true).len(), 12);
        let single = options_for(&policy(), 120_000, false);
        assert_eq!(single.len(), 1);
        assert_eq!((single[0].installments, single[0].fee_cents, single[0].total_cents), (1, 0, 120_000));
    }

    #[test]
    fn installments_are_refused_when_the_plugin_cannot_split() {
        assert!(ensure_supported(1, false).is_ok());
        assert!(ensure_supported(1, true).is_ok());
        assert!(ensure_supported(6, true).is_ok());
        assert!(ensure_supported(6, false).is_err());
    }

    #[test]
    fn rules_are_checked() {
        assert!(validate_rules(&[]).is_ok());
        let sorted = validate_rules(&[rule(7, 12, 9.999), rule(2, 6, 0.0)]).unwrap();
        assert_eq!(sorted[0].from, 2);
        assert_eq!(sorted[1].fee_percent, 10.0);
        for bad in [
            vec![rule(0, 3, 0.0)],
            vec![rule(2, 22, 0.0)],
            vec![rule(5, 3, 0.0)],
            vec![rule(2, 3, -1.0)],
            vec![rule(2, 3, 100.5)],
            vec![rule(2, 3, f64::NAN)],
            vec![rule(1, 3, 2.0)],
            vec![rule(2, 6, 0.0), rule(6, 8, 1.0)],
            vec![rule(2, 6, 0.0), rule(3, 4, 1.0)],
        ] {
            assert!(validate_rules(&bad).is_err(), "{bad:?}");
        }
        assert!(validate_rules(&(0..21).map(|_| rule(2, 3, 0.0)).collect::<Vec<_>>()).is_err());
        assert!(validate_minimums(500, 0).is_ok());
        assert!(validate_minimums(99, 0).is_err());
        assert!(validate_minimums(500, -1).is_err());
    }
}
