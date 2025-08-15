use anchor_lang::prelude::*;

#[account]
#[derive(Default)]
pub struct GlobalState {
    pub admin: Pubkey,
    pub mint: Pubkey, // Mint address for the staking token
    pub total_staked_amount: u64, // total amount of staked tokens
    pub total_staked_num: u32, // total number of staked positions
    pub reward_start_month: u32, // start month for rewards
    pub reward_start_percent: u32, // start percentage for rewards
    pub reward_end_percent: u32, // end percentage for rewards
    pub total_withdrawn_amount: u64, // total amount of withdrawn tokens
    pub minimum_stake_amount: u64, // minimum amount to stake
    pub minimum_stake_period: u32, // minimum period for staking in days
    pub total_deposit_amount: u64, // total amount of deposited tokens
    pub stake_status: bool, // stake status of the contract
    pub withdraw_status: bool, // withdraw status of the contract
}

#[account]
#[derive(Default)]
pub struct StakeState {
    // Authority of this staking position
    pub owner: Pubkey,
    // Optional timestamp for first stake (kept for compatibility)
    pub start_date: u64,
    // All individual stake entries
    pub stakes: Vec<StakeEntry>,
    pub total_staked_amount: u64, // Total amount of tokens staked
    pub withdrawn_amount: u64, // Total amount of tokens withdrawn
    pub first_referal: Option<Pubkey>, // First referral address
    pub second_referal: Option<Pubkey>, // Second referral address
    pub third_referal: Option<Pubkey>, // Third referral address
}

impl StakeState {
    pub fn space() -> usize {
        let disc: usize = 8; // Account discriminator

        // Fixed-size fields:
        // owner (32) + start_date (8) + total_staked_amount (8) + withdrawn_amount (8)
        // 3 * Option<Pubkey> = 3 * (1 + 32) = 99
        let fixed: usize = 32 + 8 + 8 + 8 + (3 * 33);

        // Stakes vector: 4 bytes for length prefix + 60 entries * 21 bytes each
        let stakes_size: usize = 4 + 60 * 21;

        disc + fixed + stakes_size
    }
}


#[derive(AnchorSerialize, AnchorDeserialize, Clone, Default, Copy)]
pub struct StakeEntry {
    pub amount: u64,     // amount of tokens staked                              
    pub stake_month: u64, // Unix timestamp when staked
    pub stake_num: u32, // Number of stakes made
    pub active: bool, // Stake information
}
