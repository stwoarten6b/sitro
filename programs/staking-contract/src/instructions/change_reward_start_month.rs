
use anchor_lang::prelude::*;
use crate::{constant::*, state::*, errors::CustomErrors::*};

#[derive(Accounts)]
#[instruction()]
pub struct ChangeRewardStartMonth<'info> {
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


pub fn change_reward_start_month(ctx: Context<ChangeRewardStartMonth>, new_month: u32) ->Result<()> {
  if ctx.accounts.admin.to_account_info().key() != ctx.accounts.global_state.admin {
    return Err(InvalidAdmin.into());
  }
  if new_month <= 0 {
    return Err(InvalidStartMonth.into());
  }

  ctx.accounts.global_state.reward_start_month = new_month;

  Ok(())
}
