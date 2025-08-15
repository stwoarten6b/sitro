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
        initialize::initialize(ctx)
    }

    pub fn change_admin(ctx: Context<ChangeAdmin>, new_admin: Pubkey) -> Result<()> {
        change_admin::change_admin(ctx, new_admin)
    }

    pub fn change_stake_period(ctx: Context<ChangeStakePeriod>, new_period: u32) -> Result<()> {
        change_stake_period::change_stake_period(ctx, new_period)
    }

    pub fn change_min_stake_amount(ctx: Context<ChangeMinStakeAmount>, new_amount: u64) -> Result<()> {
        change_min_stake_amount::change_min_stake_amount(ctx, new_amount)
    }
    pub fn change_reward_start_month(ctx: Context<ChangeRewardStartMonth>, new_month: u32) -> Result<()> {
        change_reward_start_month::change_reward_start_month(ctx, new_month)
    }
    pub fn change_reward_start_percent(ctx: Context<ChangeRewardStartPercent>, new_percent: u32) -> Result<()> {
        change_reward_start_percent::change_reward_start_percent(ctx, new_percent)
    }
    pub fn change_reward_end_percent(ctx: Context<ChangeRewardEndPercent>, new_percent: u32) -> Result<()> {
        change_reward_end_percent::change_reward_end_percent(ctx, new_percent)
    }

    pub fn change_stake_status(ctx: Context<ChangeStakeStatus>, status: bool) -> Result<()> {
        change_stake_status::change_stake_status(ctx, status)
    }
    
    pub fn change_withdraw_status(ctx: Context<ChangeWithdrawStatus>, status: bool) -> Result<()> {
        change_withdraw_status::change_withdraw_status(ctx, status)
    }

    pub fn stake(ctx: Context<Stake>, stake_amount: u64) -> Result<()> {
        stake::stake(ctx, stake_amount)
    }

    pub fn user_withdraw(ctx: Context<UserWithdraw>, withdraw_amount: u64) -> Result<()> {
        user_withdraw::user_withdraw(ctx, withdraw_amount)
    }

    pub fn admin_withdraw(ctx: Context<AdminWithdraw>, withdraw_amount: u64) -> Result<()> {
        admin_withdraw::admin_withdraw(ctx, withdraw_amount)
    }

    pub fn admin_deposit(ctx: Context<AdminDeposit>, deposit_amount: u64) -> Result<()> {
        admin_deposit::admin_deposit(ctx, deposit_amount)
    }

    
}
