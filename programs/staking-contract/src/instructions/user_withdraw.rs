use crate::{constant::*, errors::CustomErrors::*, state::*, utils::{calculate_reward, get_current_month}};
use anchor_lang::prelude::*;
use anchor_spl::token::{transfer, Mint, Token, TokenAccount, Transfer as SplTransfer};


#[derive(Accounts)]
pub struct UserWithdraw<'info> {
    #[account(
      mut,
      seeds = [GLOBAL_SEED],
      bump,
      has_one = mint, // Ensure the mint matches the global state
    )]
    pub global_state: Box<Account<'info, GlobalState>>,

    #[account(
      mut,
      seeds = [STAKE_SEED, owner.key().as_ref()],
      bump,
    )]
    pub staking_state: Box<Account<'info, StakingState>>,

    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = global_state,
    )]
    pub global_vault: Box<Account<'info, TokenAccount>>,

    #[account(mut)]
    pub mint: Account<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = mint,  
        associated_token::authority = owner,
    )]
    pub user_ata: Box<Account<'info, TokenAccount>>,

    #[account(mut)]
    pub owner: Signer<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}


pub fn user_withdraw(ctx: Context<UserWithdraw>, withdraw_amount: u64) -> Result<()> {
    let vault_token_balance = ctx.accounts.global_vault.amount;
    let global_state = &mut ctx.accounts.global_state;
    let staking_state = &mut ctx.accounts.staking_state;
    let current_month = get_current_month()?;
    let stake_period = staking_state.start_month - current_month; //difference in months
    let minimum_stake_period = global_state.minimum_stake_period;

    let user_stake_amount_result = calculate_reward(staking_state, global_state, current_month as u64);

    // Check withdraw status
    if !global_state.withdraw_status {
        return Err(InvalidWithdrawStatus.into());
    }

    // Check if the user has any stakes
    if vault_token_balance == 0 {
        return Err(NoTokenInVault.into());
    }

    // Check if the user has enough stake amount
    let user_stake_amount = match user_stake_amount_result {
        Ok(amount) => amount,
        Err(e) => return Err(e),
    };

    let rest_stake_amount = user_stake_amount - withdraw_amount;

    // Check if the user has enough stake amount to withdraw
    if user_stake_amount < withdraw_amount {
        return Err(InsufficientStakeAmount.into());
    }

    // Check if the withdraw amount is greater than the vault balance
    if withdraw_amount > vault_token_balance {
        return Err(InsufficientToken.into());
    }

    // // Check if the stake period is less than the minimum required
    // if stake_period < minimum_stake_period {
    //     return Err(InsufficientStakePeriod.into());
    // }

    let destination = &ctx.accounts.user_ata;
    let source = &ctx.accounts.global_vault;

    let seeds: &[&[&[u8]]] = &[&[
        GLOBAL_SEED,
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
    global_state.total_staked_amount = global_state
        .total_staked_amount
        .checked_sub(withdraw_amount)
        .ok_or(MathOverflow)?;
    global_state.total_staked_num = global_state
        .total_staked_num
        .checked_sub(1)
        .ok_or(MathOverflow)?;

    // Update stake state
     if let Some(last_stake) = staking_state.stakes.last_mut() {
        last_stake.amount = rest_stake_amount;
        last_stake.stake_num = 0;
    }

    staking_state.total_staked_amount = staking_state
        .total_staked_amount
        .checked_sub(withdraw_amount)
        .ok_or(MathOverflow)?;
    staking_state.start_month = current_month; // Reset start date to current month
    staking_state.withdrawn_amount = staking_state
        .withdrawn_amount
        .checked_add(withdraw_amount)
        .ok_or(MathOverflow)?;
    staking_state.owner = ctx.accounts.owner.key();
    Ok(())
}
