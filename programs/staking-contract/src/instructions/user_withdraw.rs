use anchor_lang::prelude::*;
use anchor_spl::token::{transfer, Mint, Token, TokenAccount, Transfer as SplTransfer};
use crate::{constant::*, errors::CustomErrors::*, state::*, utils::get_current_month};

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
    let global_state = &mut ctx.accounts.global_state;
    let staking_state = &mut ctx.accounts.staking_state;
    
    let current_month = get_current_month()?;
    msg!("current month {}", current_month);

    // Check withdraw status
    if !global_state.withdraw_status {
        return Err(InvalidWithdrawStatus.into());
    }

    // Check if the user has any stakes
    if ctx.accounts.global_vault.amount < withdraw_amount {
        return Err(NotEnoughTokenInVault.into());
    }

    // --- NEW LOGIC: enforce minimum staking period (4 months) ---
    let mut first_stake_month: Option<u32> = None;
    for (i, entry) in staking_state.stakes.iter().enumerate() {
        if entry.amount > 0 {
            first_stake_month = Some(i as u32);
            break;
        }
    }
    msg!("first stake month {}", first_stake_month.unwrap());

    if let Some(first_month) = first_stake_month {
        let months_elapsed = current_month.saturating_sub(first_month);
        msg!("months elapsed {}", months_elapsed);
        if months_elapsed < global_state.reward_start_month {
            msg!(
                "Withdrawal too early. First stake at month {}, only {} months elapsed",
                first_month,
                months_elapsed
            );
            return Err(TooEarlyToWithdraw.into());
        }
    } else {
        return Err(NoStakeFound.into()); // safety: no stakes found at all
    }

    let start_index = staking_state.start_month as usize;
    let mut total_available: u64 = 0;

    // accumulate from start_index to current_month
    for i in start_index..=current_month as usize {
        let entry = staking_state.stakes[i];

        if entry.amount == 0 {
            continue;
        }

        // months elapsed since this entry
        let elapsed = (current_month as i64 - i as i64).max(0) as u32;

        // base staked
        let mut reward = 0u64;

        // only start rewarding after global_state.reward_start_month
        if elapsed >= global_state.reward_start_month {
            let mut reward_percent = global_state.reward_start_percent as u64;

            // linear growth by month
            let extra = (elapsed - global_state.reward_start_month)
                .checked_mul(global_state.reward_increase_percent_per_month)
                .unwrap_or(0);

            reward_percent = reward_percent.saturating_add(extra as u64);

            // calculate reward = amount * reward_percent / 100
            reward = entry.amount
                .checked_mul(reward_percent)
                .ok_or(MathOverflow)?
                .checked_div(100)
                .ok_or(MathOverflow)?;
        }

        total_available = total_available
            .checked_add(entry.amount)
            .ok_or(MathOverflow)?
            .checked_add(reward)
            .ok_or(MathOverflow)?;
    }

    if withdraw_amount > total_available {
        return Err(WithdrawAmountTooLarge.into());
    }

    // roll forward remaining balance into next stake entry
    let remaining = total_available
        .checked_sub(withdraw_amount)
        .ok_or(MathOverflow)?;

    let next_index = (current_month + 1) as usize;
    staking_state.stakes[next_index].amount =
        staking_state.stakes[next_index].amount.checked_add(remaining).ok_or(MathOverflow)?;
    staking_state.stakes[next_index].stake_num =
        staking_state.stakes[next_index].stake_num.checked_add(1).ok_or(MathOverflow)?;

    staking_state.start_month = next_index as u32;

    staking_state.withdrawn_amount = staking_state
        .withdrawn_amount
        .checked_add(withdraw_amount)
        .ok_or(MathOverflow)?;

    global_state.total_withdrawn_amount = global_state
        .total_withdrawn_amount
        .checked_add(withdraw_amount)
        .ok_or(MathOverflow)?;
    
    global_state.total_staked_num = global_state
        .total_withdraw_number
        .checked_add(1)
        .ok_or(MathOverflow)?;

    let source = &ctx.accounts.global_vault;
    let destination = &ctx.accounts.user_ata;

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

    Ok(())
}
