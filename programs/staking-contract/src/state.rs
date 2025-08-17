use anchor_lang::prelude::*;

#[account]
#[derive(Default)]
pub struct GlobalState {
    pub admin: Pubkey,
    pub is_initialized: bool,
    pub mint: Pubkey, // Mint address for the staking token
    pub total_staked_amount: u64, // total amount of staked tokens
    pub total_staked_num: u32, // total number of staked positions
    pub reward_start_month: u32, // start month for rewards
    pub reward_start_percent: u32, // start percentage for rewards
    pub reward_increase_percent_per_month: u32, // end percentage for rewards
    pub total_withdrawn_amount: u64, // total amount of withdrawn tokens
    pub total_withdraw_number: u32,
    pub minimum_stake_amount: u64, // minimum amount to stake
    pub minimum_stake_period: u32, // minimum period for staking in days
    pub total_deposit_amount: u64, // total amount of deposited tokens
    pub stake_enabled: bool, // stake status of the contract
    pub withdraw_status: bool, // withdraw status of the contract
}

#[account]
pub struct StakingState {
    // Authority of this staking position
    pub owner: Pubkey,
    // Optional timestamp for first stake (kept for compatibility)
    pub start_month: u32,
    // All individual stake entries
    pub stakes: [StakeEntry; 60],
    pub total_referral_number: u32,
    pub total_referral_earned_amount: u64,
    pub total_staked_amount: u64, // Total amount of tokens staked
    pub withdrawn_amount: u64, // Total amount of tokens withdrawn
    pub first_referrer: Option<Pubkey>, // First referrer address
    pub second_referrer: Option<Pubkey>, // Second referrer address
    pub third_referrer: Option<Pubkey>, // Third referrer address
}


#[derive(AnchorSerialize, AnchorDeserialize, Clone, Default, Copy)]
pub struct StakeEntry {
    pub amount: u64,     // amount of tokens staked                              
    pub stake_num: u32, // Number of stakes made,
}
