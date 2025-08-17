use anchor_lang::prelude::*;
use chrono::{Datelike, NaiveDateTime, TimeZone, Utc};
use crate::{errors::CustomErrors::*, state::*};

pub fn get_current_month() -> Result<u32> {
    let current_time_i64 = Clock::get()?.unix_timestamp;

    let naive = NaiveDateTime::from_timestamp_opt(current_time_i64, 0).unwrap();
    let datetime = Utc.from_utc_datetime(&naive);

    let year = datetime.year() - 2025_i32;
    let month = datetime.month() - 1_u32;
    Ok(year as u32 * 12 + month as u32)
}

pub fn check_referrer_state(
    label: &str,
    provided_state: &mut Option<Box<Account<StakingState>>>,
    expected_key: &Option<Pubkey>,
    stake_amount: u64,
    current_month: u32,
    percentage: u64, // e.g. 5, 3, 2
) -> Result<()> {
    if provided_state.is_none() {
        if let Some(expected) = expected_key {
            msg!("{} referrer expected but not provided: {}", label, expected);
            return Err(MissingReferrer.into());
        }
    } else if let Some(state) = provided_state.as_mut() {
        if let Some(expected) = expected_key {
            if state.owner != *expected {
                msg!(
                    "{} referrer owner mismatch. Expected: {}, Found: {}",
                    label,
                    expected,
                    state.owner
                );
                return Err(InvalidReferrer.into());
            } else {
                // ✅ Reward calculation
                let reward_amount = stake_amount
                    .checked_mul(percentage)
                    .ok_or(MathOverflow)?
                    .checked_div(100)
                    .ok_or(MathOverflow)?;

                state.stakes[current_month as usize].amount =
                    state.stakes[current_month as usize]
                        .amount
                        .checked_add(reward_amount)
                        .ok_or(MathOverflow)?;

                state.stakes[current_month as usize].stake_num =
                    state.stakes[current_month as usize]
                        .stake_num
                        .checked_add(1)
                        .ok_or(MathOverflow)?;

                state.total_staked_amount = state
                    .total_staked_amount
                    .checked_add(reward_amount)
                    .ok_or(MathOverflow)?;

                msg!(
                    "{} referrer rewarded {} tokens ({}%)",
                    label,
                    reward_amount,
                    percentage
                );
            }
        }
    }
    Ok(())
}
