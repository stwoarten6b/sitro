
use anchor_lang::prelude::*;
use crate::{constant::*, state::*, errors::CustomErrors::*};



#[derive(Accounts)]
pub struct ChangeStakePeriod<'info> {
  #[account(
    mut,
    seeds = [GLOBAL_SEED],
    bump,
  )]
  pub global_state: Box<Account<'info, GlobalState>>,

  #[account(mut)]
  pub admin: Signer<'info>,

  pub system_program: Program<'info, System>,
}

pub fn change_stake_period(ctx: Context<ChangeStakePeriod>, new_period: u32) ->Result<()> {
  if ctx.accounts.admin.to_account_info().key() != ctx.accounts.global_state.admin {
    return Err(InvalidAdmin.into());
  }
  if new_period <= 3 {
    return Err(InvalidPeriod.into()); // Create a custom error for this
}

  ctx.accounts.global_state.minimum_stake_period = new_period as u32;
  Ok(())
}
