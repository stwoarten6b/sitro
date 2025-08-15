use crate::{constant::*, errors::CustomErrors::*, reward::calculate_reward, state::*};
use anchor_lang::prelude::*;
use anchor_spl::token::{transfer, Mint, Token, TokenAccount, Transfer as SplTransfer};


#[derive(Accounts)]
pub struct AdminWithdraw<'info> {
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


pub fn handle(ctx: Context<AdminWithdraw>, withdraw_amount: u64) -> Result<()> {
    let vault_token_balance = ctx.accounts.global_vault.amount;
    let global_state = &mut ctx.accounts.global_state;

    // Check if the user has any stakes
    if vault_token_balance == 0 {
        return Err(NoTokenInVault.into());
    }

    let rest_vault_amount = vault_token_balance - withdraw_amount;

    // Check if the withdraw amount is greater than the vault balance
    if withdraw_amount > vault_token_balance {
        return Err(InsufficientToken.into());
    }  

    let destination = &ctx.accounts.admin_ata;
    let source = &ctx.accounts.global_vault;

    let owner_binding = ctx.accounts.owner.key();
    let seeds: &[&[&[u8]]] = &[&[
        owner_binding.as_ref(),
        &[ctx.bumps.global_state],
    ]];
    let cpi_context = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        SplTransfer {
            from: source.to_account_info().clone(),
            to: destination.to_account_info().clone(),
            authority: global_state.to_account_info().clone(),
        },
        seeds,
    );
    transfer(cpi_context, withdraw_amount).ok();

    // Update global state
    global_state.total_withdrawn_amount = global_state
        .total_withdrawn_amount
        .checked_add(withdraw_amount)
        .ok_or(MathOverflow)?;
    global_state.total_staked_amount = rest_vault_amount;

    Ok(())
}
