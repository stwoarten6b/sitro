use anchor_lang::prelude::*;

use crate::{errors::CustomErrors::*, state::*};

// Calculate rewards across monthly stakes.
// Assumptions:
// - Reward percent every month is provided as basis points (e.g., 500 = 5%/month)
// - Only stakes with age >= 6 months are eligible.
// - Reward = sum over eligible months: monthly_amount * months_elapsed * monthly_bps / 10_000
pub fn calculate_reward(
    stake_state: &StakeState,
    global_state: &GlobalState,
    current_month: u64, // format: YYYYMM
) -> Result<u64> {
    let mut total_reward: u64 = 0;
    let mut total_amount: u64 = 0;

    let reward_start_month = global_state.reward_start_month;
    let reward_start_percent = global_state.reward_start_percent;
    let reward_end_percent = global_state.reward_end_percent;

    for stake in stake_state.stakes.iter() {
        total_amount = total_amount.checked_add(stake.amount).ok_or(MathOverflow)?;

        let stake_year = (stake.stake_month / 100) as i64;
        let stake_mon = (stake.stake_month % 100) as i64;

        let current_year = (current_month / 100) as i64;
        let current_mon = (current_month % 100) as i64;

        let month_diff = (current_year - stake_year) * 12 + (current_mon - stake_mon);
        if month_diff < 0 {
            continue;
        }
        let month_diff_u64 = month_diff as u64;

        if month_diff_u64 < reward_start_month as u64 {
            continue;
        }

        let reward_percent = if month_diff_u64 >= 12 {
            reward_end_percent
        } else {
            reward_start_percent
                + ((month_diff_u64 as u32 - reward_start_month)
                    * (reward_end_percent - reward_start_percent))
                    / (12 - reward_start_month)
        };

        let reward = stake
            .amount
            .checked_mul(reward_percent as u64)
            .ok_or(MathOverflow)?
            .checked_div(100)
            .ok_or(MathOverflow)?;

        total_reward = total_reward.checked_add(reward).ok_or(MathOverflow)?;
        total_amount = total_amount.checked_add(reward).ok_or(MathOverflow)?;
    }

    Ok(total_amount)
}
