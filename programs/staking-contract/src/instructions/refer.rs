use crate::{constant::*, errors::CustomErrors::*, state::*};
use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token};

#[derive(Accounts)]
pub struct Referral<'info> {
    #[account(
      mut,
      seeds = [GLOBAL_SEED],
      bump,
      has_one = mint
    )]
    pub global_state: Box<Account<'info, GlobalState>>,

    /// CHECK: The referrer of the user
    pub referrer: AccountInfo<'info>,

    #[account(
        mut,
        seeds = [STAKE_SEED, referrer.key().as_ref()],
        bump,
    )]
    pub referrer_staking_state: Box<Account<'info, StakingState>>,

    /// CHECK: The referrer of the user
    pub referred_user: AccountInfo<'info>,

    #[account(
        init,
        payer = admin,
        space = 8 + std::mem::size_of::<StakingState>(),
        seeds = [STAKE_SEED, referred_user.key().as_ref()],
        bump,
    )]
    pub referred_user_staking_state: Box<Account<'info, StakingState>>,

    pub mint: Box<Account<'info, Mint>>,

    #[account(
        mut,
        constraint = admin.key() == global_state.admin @InvalidAdmin
    )]
    pub admin: Signer<'info>,

    /// System program for account creation
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn refer(ctx: Context<Referral>) -> Result<()> {
    let referrer_staking_state = &mut ctx.accounts.referrer_staking_state;
    let referred_user_staking_state = &mut ctx.accounts.referred_user_staking_state;

    referrer_staking_state.total_referral_number += 1;

    referred_user_staking_state.first_referrer = Some(ctx.accounts.referrer.key());
    referred_user_staking_state.second_referrer =
        ctx.accounts.referrer_staking_state.first_referrer;
    referred_user_staking_state.third_referrer =
        ctx.accounts.referrer_staking_state.second_referrer;

    Ok(())
}
