use anchor_lang::prelude::*;

#[error_code]
pub enum CustomErrors {
    #[msg("Math operation overflow")]
    MathOverflow,

    #[msg("Lp token lock amount is smaller than minimum")]
    SmallLpLockAmount,

    #[msg("Lp token lock period is shorter than minimum")]
    ShorterLockDuration,

    #[msg("Lock period is not ended yet")]
    LockPeriodNotEnded,

    #[msg("Insufficient token balance in vault")]
    InsufficientToken,

    #[msg("Global Vault has no token")]
    NoTokenInVault,

    #[msg("LP token already withdrawn")]
    AlreadyWithdrawn,

    #[msg("Pool ID doesn't match with stored user pool ID")]
    InvalidPool,

    #[msg("Liquidity token is already withdrawn")]
    LpAlreadyWithdrawn,

    #[msg("Lock amount is more than")]
    LockMoreThanSupply,

    #[msg("Lock position does not match the derived address")]
    InvalidLock,

    #[msg("Lock extend period too short (at least 1/2 day)")]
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
    
    #[msg("Lock status is invalid, it must be true to allow staking")]
    InvalidLockStatus,
    
    #[msg("Withdraw status is invalid, it must be true to allow withdrawal")]
    InvalidWithdrawStatus,

    #[msg("Stake period exceeded maximum 5 years")]
    StakePeriodExceeded
}
