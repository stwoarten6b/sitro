use crate::{constant::*, errors::CustomErrors::*, state::*, utils::*};
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer as SplTransfer};

#[derive(Accounts)]
pub struct Stake<'info> {
    #[account(
        mut,
        seeds = [GLOBAL_SEED],
        bump,
        has_one = mint,
    )]
    pub global_state: Box<Account<'info, GlobalState>>,

    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = global_state,
    )]
    pub global_vault: Box<Account<'info, TokenAccount>>,

    pub mint: Box<Account<'info, Mint>>,

    #[account(
        init_if_needed,
        payer = owner,
        space = 8 + std::mem::size_of::<StakingState>(),
        seeds = [STAKE_SEED, owner.key().as_ref()],
        bump,
    )]
    pub staking_state: Box<Account<'info, StakingState>>,

    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = owner,
    )]
    pub owner_ata: Box<Account<'info, TokenAccount>>,

    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(mut)]
    pub direct_referrer_staking_state: Option<Box<Account<'info, StakingState>>>,

    #[account(mut)]
    pub second_referrer_staking_state: Option<Box<Account<'info, StakingState>>>,

    #[account(mut)]
    pub third_referrer_staking_state: Option<Box<Account<'info, StakingState>>>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn stake(ctx: Context<Stake>, stake_amount: u64) -> Result<()> {
    let global_state: &mut Box<Account<'_, GlobalState>> = &mut ctx.accounts.global_state;

    if !global_state.stake_enabled {
        return Err(InvalidStakeStatus.into());
    }

    let staking_state = &mut ctx.accounts.staking_state;
    let owner = &mut ctx.accounts.owner;

    let current_month = get_current_month()?;
    // Check stake status

    if staking_state.owner == Pubkey::default() {
        staking_state.owner = owner.key();
        staking_state.start_month = current_month;
        staking_state.total_staked_amount = 0;
        staking_state.withdrawn_amount = 0;
        staking_state.first_referrer = None;
        staking_state.second_referrer = None;
        staking_state.third_referrer = None;
    } else {
        staking_state.total_staked_amount += stake_amount;

        check_referrer_state(
            "Direct",
            &mut ctx.accounts.direct_referrer_staking_state,
            &staking_state.first_referrer,
            stake_amount,
            current_month,
            5_u64,
        )?;

        check_referrer_state(
            "Second",
            &mut ctx.accounts.second_referrer_staking_state,
            &staking_state.second_referrer,
            stake_amount,
            current_month,
            3_u64,
        )?;

        check_referrer_state(
            "Third",
            &mut ctx.accounts.third_referrer_staking_state,
            &staking_state.third_referrer,
            stake_amount,
            current_month,
            2_u64,
        )?;
    }

    // Initialize start_date if no stakes yet
    if staking_state.total_staked_amount == 0 {
        staking_state.start_month = current_month;
    }

    // Transfer tokens from user to vault
    let cpi_accounts = SplTransfer {
        from: ctx.accounts.owner_ata.to_account_info().clone(),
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

    staking_state.stakes[current_month as usize].amount = staking_state.stakes
        [current_month as usize]
        .amount
        .checked_add(stake_amount)
        .ok_or(MathOverflow)?;
    
    staking_state.stakes[current_month as usize].stake_num = staking_state.stakes
        [current_month as usize]
        .stake_num
        .checked_add(1_u32)
        .ok_or(MathOverflow)?;

    // Update staking_state totals
    staking_state.total_staked_amount = staking_state
        .total_staked_amount
        .checked_add(stake_amount)
        .ok_or(MathOverflow)?;

    Ok(())
}
