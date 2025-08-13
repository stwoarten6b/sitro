use anchor_lang::prelude::*;

pub mod state;

pub mod constant;

pub mod errors;

pub mod instructions;

mod reward;

use crate::instructions::*;

declare_id!("AfVCHoi2b3DxHKa3GCpiHUoqqHgrJ5LZ3bb2HGVD7Ckj");

#[program]
pub mod staking_contract {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        initialize::handle(ctx)
    }

    pub fn lock(ctx: Context<Lock>, seed: u64, lock_amount: u64) -> Result<()> {
        lock::handle(ctx, seed, lock_amount)
    }

    pub fn withdraw(ctx: Context<Withdraw>, seed: u64, bump: u8) -> Result<()> {
        withdraw::handle(ctx, seed, bump)
    }

    pub fn change_admin(ctx: Context<ChangeAdmin>, new_admin: Pubkey) -> Result<()> {
        change_admin::handle(ctx, new_admin)
    }

    pub fn change_lock_percent(ctx: Context<ChangeLockPercent>, new_amount: u64) -> Result<()> {
        change_lock_percent::handle(ctx, new_amount)
    }

    pub fn change_lock_period(ctx: Context<ChangeLockPeriod>, new_period: u64) -> Result<()> {
        change_lock_period::handle(ctx, new_period)
    }
}
