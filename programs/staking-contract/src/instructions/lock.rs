use crate::{constant::*, errors::CustomErrors::*, state::*};
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer as SplTransfer};


#[derive(Accounts)]
#[instruction(seed: u64)]
pub struct Lock<'info> {
    #[account(
        init_if_needed,
        payer = owner,
        space = LockState::space(),
        seeds = [owner.key().as_ref(), lp_mint.key().as_ref(), seed.to_le_bytes().as_ref()],
        bump,
    )]
    pub lock_state: Box<Account<'info, LockState>>,

    #[account(
      mut,
      seeds = [GLOBAL_SEED],
      bump
    )]
    pub global_state: Box<Account<'info, GlobalState>>,

    #[account(mut)]
    pub lp_mint: Box<Account<'info, Mint>>,

    #[account(mut)]
    pub base_mint: Box<Account<'info, Mint>>,

    #[account(mut)]
    pub vault_ata: Box<Account<'info, TokenAccount>>,

    #[account(mut)]
    pub user_ata: Box<Account<'info, TokenAccount>>,

    #[account(mut)]
    /// CHECK: Frontend will check for now
    pub pool: AccountInfo<'info>,

    #[account(mut)]
    pub owner: Signer<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn handle(ctx: Context<Lock>, seed: u64, lock_amount: u64) -> Result<()> {
    msg!("{}", ctx.accounts.lp_mint.supply);
    let minumum_lock_amount = ctx
        .accounts
        .lp_mint
        .supply
        .checked_div(10000)
        .ok_or(MathOverflow)?
        .checked_mul(ctx.accounts.global_state.minimum_lock_percent as u64)
        .ok_or(MathOverflow)?;
    if lock_amount < minumum_lock_amount {
        return Err(SmallLpLockAmount.into());
    }

    let lock_state = &mut ctx.accounts.lock_state;
    let current_time_i64 = Clock::get()?.unix_timestamp;
    
    // Calculate current month from timestamp
    let current_month = ((current_time_i64 / SECONDS_PER_MONTH) % 60) as u8;
    
    // Calculate month index relative to first stake
    let month_index = if lock_state.total_amount == 0 {
        // First time staking, set start date and month
        lock_state.start_date = current_time_i64 as u64;
        lock_state.current_month = current_month;
        current_month
    } else {
        // Calculate relative month index from start date
        let start_time = lock_state.start_date as i64;
        let months_elapsed = (current_time_i64 - start_time) / SECONDS_PER_MONTH;
        if months_elapsed >= 60 {
            return Err(StakePeriodExceeded.into());
        }
        months_elapsed as u8
    };

    let destination = &ctx.accounts.vault_ata;
    let source = &ctx.accounts.user_ata;
    let token_program = &ctx.accounts.token_program;
    let authority = &ctx.accounts.owner;
    let global_state = &mut ctx.accounts.global_state;

    // Transfer tokens from taker to initializer
    let cpi_accounts = SplTransfer {
        from: source.to_account_info().clone(),
        to: destination.to_account_info().clone(),
        authority: authority.to_account_info().clone(),
    };
    let cpi_program = token_program.to_account_info();

    token::transfer(CpiContext::new(cpi_program, cpi_accounts), lock_amount)?;

    // Update lock state
    lock_state.owner = ctx.accounts.owner.key();
    lock_state.lp_mint = ctx.accounts.lp_mint.key();
    
    // Add amount to the current month (accumulate if same month)
    lock_state.monthly_stakes[month_index as usize] = lock_state
        .monthly_stakes[month_index as usize]
        .checked_add(lock_amount)
        .ok_or(MathOverflow)?;
    
    // Update total amount
    lock_state.total_amount = lock_state
        .total_amount
        .checked_add(lock_amount)
        .ok_or(MathOverflow)?;

    // increase locked times
    global_state.locked_lp_num += 1;

    Ok(())
}

