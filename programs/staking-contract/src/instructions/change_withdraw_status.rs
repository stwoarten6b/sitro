
use anchor_lang::prelude::*;
use crate::{constant::*, state::*, errors::CustomErrors::*};



#[derive(Accounts)]
#[instruction()]
pub struct ChangeWithdrawStatus<'info> {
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

pub fn change_withdraw_status(ctx: Context<ChangeWithdrawStatus>, status: bool) ->Result<()> {
  ctx.accounts.global_state.withdraw_status = status;
  Ok(())
}
