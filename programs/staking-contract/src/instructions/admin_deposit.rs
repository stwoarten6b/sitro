use crate::{constant::*, errors::CustomErrors::*, state::*};
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer as SplTransfer};


#[derive(Accounts)]
pub struct AdminDeposit<'info> {

    #[account(
      mut,
      seeds = [GLOBAL_SEED],
      bump
    )]
    pub global_state: Box<Account<'info, GlobalState>>,

     #[account(
        mut,
        token::authority = global_state,
    )]
    pub global_vault: Box<Account<'info, TokenAccount>>,

    #[account(mut)]
    pub admin_ata: Box<Account<'info, TokenAccount>>,

    #[account(mut)]
    pub owner: Signer<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn admin_deposit(ctx: Context<AdminDeposit>, deposit_amount: u64) -> Result<()> {
    let global_state = &mut ctx.accounts.global_state;

    // Check deposit amount
    if deposit_amount == 0 {
        return Err(ZeroDepositAmount.into());
    }

    // Transfer tokens from user to vault
    let cpi_accounts = SplTransfer {
        from: ctx.accounts.admin_ata.to_account_info().clone(),
        to: ctx.accounts.global_vault.to_account_info().clone(),
        authority: ctx.accounts.owner.to_account_info().clone(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    token::transfer(CpiContext::new(cpi_program, cpi_accounts), deposit_amount)?;

    // Update global state
    global_state.total_deposit_amount += deposit_amount;
    global_state.total_staked_amount += deposit_amount;
    

    Ok(())
}
