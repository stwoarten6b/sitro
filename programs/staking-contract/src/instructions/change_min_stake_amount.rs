
use anchor_lang::prelude::*;
use crate::{constant::*, state::*, errors::CustomErrors::*};

#[derive(Accounts)]
#[instruction()]
pub struct ChangeMinStakeAmount<'info> {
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


pub fn change_min_stake_amount(ctx: Context<ChangeMinStakeAmount>, new_amount: u64) ->Result<()> {
  if ctx.accounts.admin.to_account_info().key() != ctx.accounts.global_state.admin {
    return Err(InvalidAdmin.into());
  }
  if new_amount <= 0 {
    return Err(InvalidAmount.into());
  }


  ctx.accounts.global_state.minimum_stake_amount = new_amount;

  Ok(())
}
