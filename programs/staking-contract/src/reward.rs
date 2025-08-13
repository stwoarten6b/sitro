use anchor_lang::prelude::*;

use crate::{constant::*, state::LockState};

// Calculate rewards across monthly stakes.
// Assumptions:
// - Reward percent every month is provided as basis points (e.g., 500 = 5%/month)
// - Only stakes with age >= 6 months are eligible.
// - Reward = sum over eligible months: monthly_amount * months_elapsed * monthly_bps / 10_000
pub fn calculate_rewards(
    lock_state: &LockState,
    current_ts: i64,
    monthly_bps: u64,
) -> Result<u64> {
    let mut total_reward: u128 = 0;
    let start_time = lock_state.start_date as i64;
    
    for (month_index, monthly_amount) in lock_state.monthly_stakes.iter().enumerate() {
        if *monthly_amount == 0 {
            continue; // Skip months with no stakes
        }
        
        let month_start_time = start_time + (month_index as i64 * SECONDS_PER_MONTH);
        let age = current_ts.saturating_sub(month_start_time);
        
        if age < SIX_MONTHS_SECONDS {
            continue; // Skip if less than 6 months old
        }
        
        let months_elapsed: i64 = age / SECONDS_PER_MONTH;
        if months_elapsed <= 0 {
            continue;
        }
        
        // monthly_amount * months_elapsed * bps / 10_000
        let reward: u128 = (*monthly_amount as u128)
            .saturating_mul(months_elapsed as u128)
            .saturating_mul(monthly_bps as u128)
            / 10_000u128;
        total_reward = total_reward.saturating_add(reward);
    }
    Ok(total_reward as u64)
}



