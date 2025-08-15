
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

  #[account(
    mut,
    constraint = admin.key() == global_state.admin @InvalidAdmin
  )]
  pub admin: Signer<'info>,

  pub system_program: Program<'info, System>,
}

pub fn change_stake_enabled(ctx: Context<ChangeStakeStatus>, status: bool) ->Result<()> {
  ctx.accounts.global_state.stake_enabled = status;
  Ok(())
}
