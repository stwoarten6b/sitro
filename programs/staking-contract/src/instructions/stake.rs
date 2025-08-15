use crate::{constant::*, errors::CustomErrors::*, state::*};
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer as SplTransfer};

use chrono::{Datelike, NaiveDateTime, TimeZone, Utc};

#[derive(Accounts)]
pub struct Stake<'info> {
    #[account(
        init,
        payer = owner,
        space = StakeState::space(),
        seeds = [LOCK_SEED, owner.key().as_ref()],
        bump,
    )]
    pub stake_state: Box<Account<'info, StakeState>>,

    #[account(
      mut,
      seeds = [GLOBAL_SEED],
      bump
    )]
    pub global_state: Box<Account<'info, GlobalState>>,

    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = global_state,
    )]
    pub global_vault: Box<Account<'info, TokenAccount>>,

    #[account(mut)]
    pub mint: Account<'info, Mint>,

    #[account(mut)]
    pub user_ata: Box<Account<'info, TokenAccount>>,

    #[account(mut)]
    pub owner: Signer<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn stake(ctx: Context<Stake>, stake_amount: u64) -> Result<()> {
    let global_state = &mut ctx.accounts.global_state;
    let minimum_stake_amount = global_state.minimum_stake_amount;

    // Check stake status
    if !global_state.stake_status {
        return Err(InvalidStakeStatus.into());
    }

    // Check minimum stake
    if stake_amount < minimum_stake_amount {
        return Err(SmallStakeAmount.into());
    }

    let stake_state = &mut ctx.accounts.stake_state;
    let current_time_i64 = Clock::get()?.unix_timestamp;

    let naive = NaiveDateTime::from_timestamp_opt(current_time_i64, 0).unwrap();
    let datetime = Utc.from_utc_datetime(&naive);

    let year = datetime.year();
    let month = datetime.month();

    let current_month = year as u64 * 100 + month as u64;

    // // Convert current timestamp to "month number" (approximate)
    // let current_month = current_time_i64 / 30 / 24 / 60 / 60;

    // Initialize start_date if no stakes yet
    if stake_state.stakes.is_empty() {
        stake_state.start_date = current_month;
    }

    // Transfer tokens from user to vault
    let cpi_accounts = SplTransfer {
        from: ctx.accounts.user_ata.to_account_info().clone(),
        to: ctx.accounts.global_vault.to_account_info().clone(),
        authority: ctx.accounts.owner.to_account_info().clone(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    token::transfer(CpiContext::new(cpi_program, cpi_accounts), stake_amount)?;

    // Update global state
    global_state.total_staked_amount = global_state
        .total_staked_amount
        .checked_add(stake_amount)
        .ok_or(MathOverflow)?;
    global_state.total_staked_num = global_state
        .total_staked_num
        .checked_add(1)
        .ok_or(MathOverflow)?;

    // Set owner
    stake_state.owner = ctx.accounts.owner.key();

    // Aggregate or create new StakeEntry
    if let Some(entry) = stake_state
        .stakes
        .iter_mut()
        .find(|e| e.stake_month == current_month as u64)
    {
        // Same month: update existing entry
        entry.amount = entry.amount.checked_add(stake_amount).ok_or(MathOverflow)?;
        entry.stake_num = entry.stake_num.checked_add(1).ok_or(MathOverflow)?;
        entry.active = false;
    } else {
        // New month: push new entry
        stake_state.stakes.push(StakeEntry {
            amount: stake_amount,
            stake_month: current_month,
            stake_num: 1,
            active: false,
        });
    }

    // Update stake_state totals
    stake_state.total_staked_amount = stake_state
        .total_staked_amount
        .checked_add(stake_amount)
        .ok_or(MathOverflow)?;

    stake_state.start_date = current_month;

    Ok(())
}
