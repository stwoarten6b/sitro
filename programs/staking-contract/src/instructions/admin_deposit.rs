use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer as SplTransfer};
use crate::{constant::*, errors::CustomErrors::*, state::*};

#[derive(Accounts)]
pub struct AdminDeposit<'info> {
    #[account(
      mut,
      seeds = [GLOBAL_SEED],
      bump,
      has_one = mint
    )]
    pub global_state: Box<Account<'info, GlobalState>>,

     #[account(
        mut,
        associated_token::mint = mint,  
        associated_token::authority = global_state,
    )]
    pub global_vault: Box<Account<'info, TokenAccount>>,
    
    #[account(
        mut,
        associated_token::mint = mint,  
        associated_token::authority = admin,
    )]
    pub admin_ata: Box<Account<'info, TokenAccount>>,

    pub mint: Box<Account<'info, Mint>>,

    #[account(
        mut,
        constraint = global_state.admin == admin.key() @NotAdmin
    )]
    pub admin: Signer<'info>,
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
        authority: ctx.accounts.admin.to_account_info().clone(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    token::transfer(CpiContext::new(cpi_program, cpi_accounts), deposit_amount)?;

    // Update global state
    global_state.total_deposit_amount += deposit_amount;
    global_state.total_staked_amount += deposit_amount;
    

    Ok(())
}
