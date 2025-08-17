use anchor_lang::prelude::*;

use crate::{constant::*, errors::CustomErrors::*, state::*};

use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{Mint, Token, TokenAccount};

use std::mem::size_of;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        seeds = [GLOBAL_SEED],
        bump,
        space = 8 + size_of::<GlobalState>(),
        payer = admin
    )]
    pub global_state: Box<Account<'info, GlobalState>>,

    #[account(
        init,
        payer = admin,
        associated_token::mint = mint,
        associated_token::authority = global_state,
    )]
    pub global_vault: Box<Account<'info, TokenAccount>>,

    /// The token mint for G-Bonk
    pub mint: Box<Account<'info, Mint>>,

    #[account(mut)]
    pub admin: Signer<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

pub fn initialize(
    ctx: Context<Initialize>,
    minimum_stake_amount: u64,
    minimum_stake_period: u32,
    reward_start_month: u32,
    reward_start_percent: u32,
    reward_increase_percent_per_month: u32,
) -> Result<()> {
    let global_state = &mut ctx.accounts.global_state;

    if global_state.is_initialized {
        return Err(AlreadyInitialized.into());
    }
    global_state.is_initialized = true;
    global_state.admin = ctx.accounts.admin.key();
    global_state.mint = ctx.accounts.mint.key();
    global_state.minimum_stake_amount = minimum_stake_amount; // Set a sensible default minimum stake amount
    global_state.minimum_stake_period = minimum_stake_period; // Set a sensible default minimum stake period in months
    global_state.total_staked_amount = 0; // Initialize total staked amount
    global_state.total_staked_num = 0; // Initialize total staked positions
    global_state.reward_start_month = reward_start_month; // Default to 6 months
    global_state.reward_start_percent = reward_start_percent; // Default to 4% start reward
    global_state.reward_increase_percent_per_month = reward_increase_percent_per_month; // Default to 10% end reward
    global_state.total_withdrawn_amount = 0; // Initialize total withdrawn amount
    global_state.total_withdraw_number = 0; // Initialize total withdrawn amount
    global_state.total_deposit_amount = 0; // Initialize total deposited amount
    global_state.stake_enabled = true; // Initialize stake status
    global_state.withdraw_status = true; // Initialize withdraw status

    Ok(())
}
