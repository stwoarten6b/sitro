use anchor_lang::prelude::*;
use chrono::{Datelike, NaiveDateTime, TimeZone, Utc};
use crate::{errors::CustomErrors::*, state::*};

// Calculate rewards across monthly stakes.
// Assumptions:
// - Reward percent every month is provided as basis points (e.g., 500 = 5%/month)
// - Only stakes with age >= 6 months are eligible.
// - Reward = sum over eligible months: monthly_amount * months_elapsed * monthly_bps / 10_000
pub fn calculate_reward(
    staking_state: &StakingState,
    global_state: &GlobalState,
    current_month: u64, // format: YYYYMM
) -> Result<u64> {
    let mut total_reward: u64 = 0;
    let mut total_amount: u64 = 0;

    let reward_start_month = global_state.reward_start_month;
    let reward_start_percent = global_state.reward_start_percent;
    let reward_increase_percent_per_month = global_state.reward_increase_percent_per_month;

    // for stake in staking_state.stakes.iter() {
    //     total_amount = total_amount.checked_add(stake.amount).ok_or(MathOverflow)?;

    //     let current_year = (current_month / 100) as i64;
    //     let current_mon = (current_month % 100) as i64;

    //     let month_diff = (current_year - stake_year) * 12 + (current_mon - stake_mon);
    //     if month_diff < 0 {
    //         continue;
    //     }
    //     let month_diff_u64 = month_diff as u64;

    //     if month_diff_u64 < reward_start_month as u64 {
    //         continue;
    //     }

    //     let reward_percent = if month_diff_u64 >= 12 {
    //         reward_end_percent
    //     } else {
    //         reward_start_percent
    //             + ((month_diff_u64 as u32 - reward_start_month)
    //                 * (reward_end_percent - reward_start_percent))
    //                 / (12 - reward_start_month)
    //     };

    //     let reward = stake
    //         .amount
    //         .checked_mul(reward_percent as u64)
    //         .ok_or(MathOverflow)?
    //         .checked_div(100)
    //         .ok_or(MathOverflow)?;

    //     total_reward = total_reward.checked_add(reward).ok_or(MathOverflow)?;
    //     total_amount = total_amount.checked_add(reward).ok_or(MathOverflow)?;
    // }

    // Ok(total_amount)
    Ok(1000000)
}







pub fn get_current_month() -> Result<u32> {
    let current_time_i64 = Clock::get()?.unix_timestamp;

    let naive = NaiveDateTime::from_timestamp_opt(current_time_i64, 0).unwrap();
    let datetime = Utc.from_utc_datetime(&naive);

    let year = datetime.year() - 2025_i32;
    let month = datetime.month();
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
