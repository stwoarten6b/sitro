
use anchor_lang::prelude::*;
use crate::{constant::*, state::*, errors::CustomErrors::*};

#[derive(Accounts)]
#[instruction()]
pub struct ChangeRewardEndPercent<'info> {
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


pub fn change_reward_increase_percent_per_month(ctx: Context<ChangeRewardEndPercent>, new_percent: u32) ->Result<()> {
  if ctx.accounts.admin.to_account_info().key() != ctx.accounts.global_state.admin {
    return Err(InvalidAdmin.into());
  }
  if new_percent <= 0 && new_percent > 30 {
    return Err(InvalidEndPercent.into());
  }

  ctx.accounts.global_state.reward_increase_percent_per_month = new_percent;

  Ok(())
}
