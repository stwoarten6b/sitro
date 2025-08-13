pub const MINIMUM_LOCK_DURATION: u64 = 10;   //  it should be modified to 86400 * 2 after test

pub const MINIMUM_LOCK_PERCENT: u32 = 0; // 25%

pub const GLOBAL_SEED: &[u8] = b"GLOBAL_SEED";

pub const LOCK_SEED: &[u8] = b"LOCK_SEED";

pub const VAULT_SEED: &[u8] = b"VAULT_SEED";

pub const MINIMUM_LOCK_INCREASE_DURATION: u64 = 43200;  // 12 hours

// Maximum number of months for staking (5 years × 12 months)
pub const MAX_STAKE_MONTHS: usize = 60;

// Reward related constants
pub const SECONDS_PER_MONTH: i64 = 30 * 24 * 60 * 60; // approximate month
pub const SIX_MONTHS_SECONDS: i64 = 6 * SECONDS_PER_MONTH;


