
use anchor_lang::prelude::*;
use crate::{constant::*, state::*, errors::CustomErrors::*};



#[derive(Accounts)]
pub struct ChangeStakeStatus<'info> {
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

pub fn change_stake_status(ctx: Context<ChangeStakeStatus>, status: bool) ->Result<()> {
  if ctx.accounts.admin.to_account_info().key() != ctx.accounts.global_state.admin {
    return Err(InvalidAdmin.into());
  }
  
  ctx.accounts.global_state.stake_status = status;
  Ok(())
}
