use anchor_lang::prelude::*;

#[account]
#[derive(Default)]
pub struct GlobalState {
    pub admin: Pubkey,
    pub locked_lp_num: u32,  // total lock num by users
    pub withdraw_times: u32, // total withdrawn numbers
    pub minimum_lock_duration: u64,
    pub minimum_lock_percent: u32,
}

#[account]
#[derive(Default)]
pub struct LockState {
    // Authority of this staking position
    pub owner: Pubkey,
    // LP mint address
    pub lp_mint: Pubkey,
    // Optional timestamp for first stake (kept for compatibility)
    pub start_date: u64,
    // Monthly stake amounts (fixed size array for 60 months)
    pub monthly_stakes: [u64; 60],
    // Current month index (0-59)
    pub current_month: u8,
    // Sum of all amounts currently staked (cached)
    pub total_amount: u64,
}

impl LockState {
    pub fn space() -> usize {
        // discriminator
        let disc: usize = 8;
        // owner (32) + lp_mint (32) + start_date (8) + current_month (1) + total_amount (8) + monthly_stakes (60 * 8)
        let fixed: usize = 32 + 32 + 8 + 1 + 8 + (60 * 8);
        disc + fixed
    }
}


