use anchor_lang::prelude::*;

#[error_code]
pub enum CustomErrors {

    #[msg("NotAdmin")]
    NotAdmin,

    #[msg("AlreadyInitialized")]
    AlreadyInitialized,
    
    #[msg("Math operation overflow")]
    MathOverflow,

    #[msg("Lp token stake amount is smaller than minimum")]
    SmallLpStakeAmount,

    #[msg("Lp token stake period is shorter than minimum")]
    ShorterStakeDuration,

    #[msg("Stake period is not ended yet")]
    StakePeriodNotEnded,

    #[msg("Insufficient token balance in vault")]
    InsufficientToken,

    #[msg("Global Vault has no token")]
    NoTokenInVault,

    #[msg("Global Vault does not have enough token")]
    NotEnoughTokenInVault,

    #[msg("Global Vault does not have enough token")]
    WithdrawAmountTooLarge,

    #[msg("Stake amount is more than")]
    StakeMoreThanSupply,

    #[msg("Stake position does not match the derived address")]
    InvalidStake,

    #[msg("Stake extend period too short (at least 1/2 day)")]
    ShortExtendTime,

    #[msg("Incorrect Admin")]
    InvalidAdmin,

    #[msg("Change minimum stake period invalid")]
    InvalidPeriod,

    #[msg("Change minimum stake amount invalid")]
    InvalidAmount,

    #[msg("Change reward start month invalid")]
    InvalidStartMonth,

    #[msg("Change reward start percent invalid")]
    InvalidStartPercent,
    
    #[msg("Change reward end percent invalid")]
    InvalidEndPercent,

    #[msg("stake amount is smaller than minimum")]
    SmallStakeAmount,

    #[msg("stake period is smaller than minimum when user withdraw")]
    InsufficientStakePeriod,

    #[msg("stake amount is smaller than withdraw amount when user withdraw")]
    InsufficientStakeAmount,
    
    #[msg("deposit amount is invalid, it must be greater than zero")]
    ZeroDepositAmount,
    
    #[msg("Stake status is invalid, it must be true to allow staking")]
    InvalidStakeStatus,
    
    #[msg("Withdraw status is invalid, it must be true to allow withdrawal")]
    InvalidWithdrawStatus,

    #[msg("Stake period exceeded maximum 5 years")]
    StakePeriodExceeded,

    #[msg("Referrer account not provided")]
    MissingReferrer,

    #[msg("Referrer account provided is invalid")]
    InvalidReferrer,

    #[msg("Can't withdraw now, you are in cliff period")]
    TooEarlyToWithdraw,

    #[msg("No stake for you yet")]
    NoStakeFound
}
