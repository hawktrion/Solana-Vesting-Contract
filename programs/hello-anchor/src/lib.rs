use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};
use anchor_spl::token_2022::{transfer_checked, Token2022};
use anchor_spl::token_interface::{Mint, TokenAccount, TransferChecked};
use std::str::FromStr;
declare_id!("6i39BwJUfGjCHW4kAtnEEjv4AK7Vh7oNhkiiSAUkf8Rn");

#[program]
mod hello_anchor {
    use super::*;
    pub fn initialize(ctx: Context<Initialize>, owner: Pubkey, mint_key: Pubkey) -> Result<()> {
        require_keys_eq!(
            ctx.accounts.signer.key(),
            owner,
            CustomError::UnauthorizedInit
        );
        require_keys_eq!(
            ctx.accounts.token_mint.key(),
            mint_key,
            CustomError::TokenMisMatched
        );
        require_keys_eq!(
            ctx.accounts.vesting_token_account.mint,
            ctx.accounts.token_mint.key(),
            CustomError::InvalidTokenMint
        );
        require_keys_eq!(
            ctx.accounts.liquidity_token_account.mint,
            ctx.accounts.token_mint.key(),
            CustomError::InvalidTokenMint
        );
        let config = &mut ctx.accounts.config;
        config.owner = ctx.accounts.signer.key();
        config.vesting_token_account = ctx.accounts.vesting_token_account.key();
        config.liquidity_token_account = ctx.accounts.liquidity_token_account.key();
        config.liquidity_withdraw_auth = ctx.accounts.signer.key();
        config.token_mint = ctx.accounts.token_mint.key();
        config.total = 0;
        config.total_allocated = 33_938_669_000_000; // Include Decimals
        config.liquidity_total_lock = 23_090_836_000_000; // Include Decimals
        config.liquidity_withdraw = 0; // Include Decimals
        config.liquidity_locked = 0; // Include Decimals
        config.start_at = 0;
        config.total_claimed = 0;
        config.last_release_at = 0;
        config.created_at = Clock::get()?.unix_timestamp;
        config.updated_at = Clock::get()?.unix_timestamp;

        Ok(())
    }

    pub fn vesting_start(ctx: Context<OwnerOnly>, start_at: i64) -> Result<()> {
        let config = &mut ctx.accounts.config;
        require_keys_eq!(
            ctx.accounts.owner.key(),
            config.owner,
            CustomError::UnauthorizedOwner
        );
        require!(config.start_at == 0, CustomError::VestingAlreadyStarted);
        require!(
            config.total == config.total_allocated,
            CustomError::TreasuryUnderfunded
        );

        require!(
            config.liquidity_locked == config.liquidity_total_lock,
            CustomError::LiquidityTreasuryUnderfunded
        );
        let current_time = Clock::get()?.unix_timestamp;
        require!(start_at > current_time, CustomError::StartTimeMustBeFuture);
        let start_at_normalized = start_at - (start_at % 86400);
        config.start_at = start_at_normalized;
        config.updated_at = Clock::get()?.unix_timestamp;
        Ok(())
    }
    pub fn add_amount_treasury(ctx: Context<AddInTreasury>, amount: u64) -> Result<()> {
        let config = &mut ctx.accounts.config;
        require_keys_eq!(
            ctx.accounts.owner.key(),
            config.owner,
            CustomError::UnauthorizedOwner
        );

        require_keys_eq!(
            config.token_mint,
            ctx.accounts.token_mint.key(),
            CustomError::InvalidTokenMint
        );
        let new_total = config
            .total
            .checked_add(amount)
            .ok_or(CustomError::ArithmeticOverflow)?;
        require!(amount > 0, CustomError::InvalidAmount);
        require!(
            new_total <= config.total_allocated,
            CustomError::TreasuryAllocationExceeded
        );
        require_keys_eq!(
            ctx.accounts.user_token_account.mint,
            ctx.accounts.token_mint.key(),
            CustomError::InvalidTokenMint
        );

        require_keys_eq!(
            ctx.accounts.user_token_account.owner,
            ctx.accounts.owner.key(),
            CustomError::InvalidOwnerTokenAccount
        );

        require_keys_eq!(
            ctx.accounts.vesting_token_account.mint,
            ctx.accounts.token_mint.key(),
            CustomError::InvalidTokenMint
        );

        let mint_decimals = ctx.accounts.token_mint.decimals;
        let cpi_accounts = TransferChecked {
            from: ctx.accounts.user_token_account.to_account_info(),
            mint: ctx.accounts.token_mint.to_account_info(),
            to: ctx.accounts.vesting_token_account.to_account_info(),
            authority: ctx.accounts.owner.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
        transfer_checked(cpi_ctx, amount, mint_decimals)?;
        config.total = config
            .total
            .checked_add(amount)
            .ok_or(CustomError::ArithmeticOverflow)?;

        Ok(())
    }
    pub fn add_amount_liquidity_locked(
        ctx: Context<AddLiquidityLocked>,
        amount: u64,
    ) -> Result<()> {
        let config = &mut ctx.accounts.config;
        require_keys_eq!(
            ctx.accounts.owner.key(),
            config.owner,
            CustomError::UnauthorizedOwner
        );

        require_keys_eq!(
            config.token_mint,
            ctx.accounts.token_mint.key(),
            CustomError::InvalidTokenMint
        );
        let new_total = config
            .liquidity_locked
            .checked_add(amount)
            .ok_or(CustomError::ArithmeticOverflow)?;
        require!(amount > 0, CustomError::InvalidAmount);
        require!(
            new_total <= config.liquidity_total_lock,
            CustomError::LiquidityLimitExceeded
        );
        require_keys_eq!(
            ctx.accounts.user_token_account.mint,
            ctx.accounts.token_mint.key(),
            CustomError::InvalidTokenMint
        );

        require_keys_eq!(
            ctx.accounts.user_token_account.owner,
            ctx.accounts.owner.key(),
            CustomError::InvalidOwnerTokenAccount
        );

        require_keys_eq!(
            ctx.accounts.liquidity_token_account.mint,
            ctx.accounts.token_mint.key(),
            CustomError::InvalidTokenMint
        );

        let mint_decimals = ctx.accounts.token_mint.decimals;
        let cpi_accounts = TransferChecked {
            from: ctx.accounts.user_token_account.to_account_info(),
            mint: ctx.accounts.token_mint.to_account_info(),
            to: ctx.accounts.liquidity_token_account.to_account_info(),
            authority: ctx.accounts.owner.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
        transfer_checked(cpi_ctx, amount, mint_decimals)?;
        config.liquidity_locked = config
            .liquidity_locked
            .checked_add(amount)
            .ok_or(CustomError::ArithmeticOverflow)?;

        Ok(())
    }
    pub fn user_entire_vesting(ctx: Context<UserEntireVesting>) -> Result<()> {
        let config = &mut ctx.accounts.config;
        require!(config.start_at != 0, CustomError::VestingNotYetStarted);
        let user_pubkey = ctx.accounts.signer.key();
        let (alloc) =
            get_allocation_for_signer(&user_pubkey).ok_or(CustomError::UserNotInWhitelist)?;

        msg!("User is whitelisted with allocation 18 Month: {}", alloc);
        let user_state = &mut ctx.accounts.user_state;
        user_state.user = user_pubkey;
        user_state.allocated = alloc;
        user_state.claimed = 0;
        user_state.last_claim_at = 0;
        let now = Clock::get()?.unix_timestamp;
        user_state.created_at = now;
        user_state.updated_at = now;
        Ok(())
    }

    pub fn claim_airdrop(ctx: Context<ClaimAirdrop>) -> Result<()> {
        let config = &mut ctx.accounts.config;
        let user_state = &mut ctx.accounts.user_state;

        require_keys_eq!(
            ctx.accounts.token_mint.key(),
            config.token_mint,
            CustomError::InvalidTokenMint
        );

        require_keys_eq!(
            ctx.accounts.user_token_account.owner,
            ctx.accounts.user.key(),
            CustomError::InvalidDestination
        );

        require_keys_eq!(
            ctx.accounts.user_token_account.mint,
            config.token_mint,
            CustomError::InvalidTokenMint
        );
        require!(config.start_at != 0, CustomError::VestingNotYetStarted);
        let now = Clock::get()?.unix_timestamp;
        require!(now >= config.start_at, CustomError::VestingNotYetStarted);

        if user_state.last_claim_at != 0 {
            let is_same = same_day(user_state.last_claim_at, now);
            if is_same {
                return Err(CustomError::AlreadyClaimedToday.into());
            }
        }

        let total_unlocked = calculate_unlocked(config.start_at, now, user_state.allocated)?;

        let claimable = total_unlocked
            .checked_sub(user_state.claimed)
            .ok_or(CustomError::ArithmeticUnderflow)?;
        let new_total_claimed = config
            .total_claimed
            .checked_add(claimable)
            .ok_or(CustomError::ArithmeticOverflow)?;

        require!(
            new_total_claimed <= config.total_allocated,
            CustomError::ExceedsAllocation
        );
        let remaining_obligations_after_claim = config
            .total_allocated
            .checked_sub(new_total_claimed)
            .ok_or(CustomError::ArithmeticUnderflow)?;
        let remaining_vault = ctx.accounts.vesting_token_account.amount;

        require!(
            remaining_vault >= remaining_obligations_after_claim,
            CustomError::TreasuryUnderfunded
        );
        require!(
            ctx.accounts.vesting_token_account.amount >= claimable,
            CustomError::InsufficientTreasuryBalance
        );
        require!(claimable > 0, CustomError::NothingToClaim);

        let mint_decimals = ctx.accounts.token_mint.decimals;

        let cpi_accounts = TransferChecked {
            from: ctx.accounts.vesting_token_account.to_account_info(),
            mint: ctx.accounts.token_mint.to_account_info(),
            to: ctx.accounts.user_token_account.to_account_info(),
            authority: config.to_account_info(),
        };

        // PDA signer seeds (must match how vesting authority PDA was derived)
        let bump = ctx.bumps.config;
        let seeds = &[b"sosana-vesting".as_ref(), &[bump]];
        let signer = &[&seeds[..]];

        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
            signer,
        );

        transfer_checked(cpi_ctx, claimable, mint_decimals)?;
        config.total_claimed = config
            .total_claimed
            .checked_add(claimable)
            .ok_or(CustomError::ArithmeticOverflow)?;

        user_state.claimed = user_state
            .claimed
            .checked_add(claimable)
            .ok_or(CustomError::ArithmeticOverflow)?;
        user_state.last_claim_at = now;
        user_state.updated_at = now;
        Ok(())
    }
    pub fn update_liquidity_withdraw_auth(ctx: Context<OwnerOnly>, user: Pubkey) -> Result<()> {
        let config = &mut ctx.accounts.config;
        require_keys_eq!(
            ctx.accounts.owner.key(),
            config.owner,
            CustomError::UnauthorizedOwner
        );
        config.liquidity_withdraw_auth = user;
        config.updated_at = Clock::get()?.unix_timestamp;
        Ok(())
    }
    pub fn withdraw_from_liquidity(ctx: Context<WithdrawFromLiquidity>) -> Result<()> {
        let config = &mut ctx.accounts.config;
        require_keys_eq!(
            ctx.accounts.token_mint.key(),
            config.token_mint,
            CustomError::InvalidTokenMint
        );
        require_keys_eq!(
            ctx.accounts.owner.key(),
            config.liquidity_withdraw_auth,
            CustomError::UnauthorizedOwner
        );

        require_keys_eq!(
            ctx.accounts.user_token_account.owner,
            ctx.accounts.owner.key(),
            CustomError::InvalidDestination
        );

        require_keys_eq!(
            ctx.accounts.user_token_account.mint,
            config.token_mint,
            CustomError::InvalidTokenMint
        );
        require!(config.start_at != 0, CustomError::VestingNotYetStarted);

        let now = Clock::get()?.unix_timestamp;
        require!(now >= config.start_at, CustomError::VestingNotYetStarted);

        if config.last_release_at != 0 {
            let is_same = same_day(config.last_release_at, now);
            if is_same {
                return Err(CustomError::LiquidityAlreadyWithdrawnToday.into());
            }
        }
        //config.start_at
        let total_unlocked =
            calculate_unlocked_liquidity(config.start_at, now, config.liquidity_total_lock)?;

        let unlock = total_unlocked
            .checked_sub(config.liquidity_withdraw)
            .ok_or(CustomError::ArithmeticUnderflow)?;

        // Prevent over-withdraw
        let new_total_withdraw = config
            .liquidity_withdraw
            .checked_add(unlock)
            .ok_or(CustomError::ArithmeticOverflow)?;

        require!(
            new_total_withdraw <= config.liquidity_total_lock,
            CustomError::ExceedsAllocation
        );

        let outstanding_liquidity = config
            .liquidity_total_lock
            .checked_sub(config.liquidity_withdraw)
            .ok_or(CustomError::ArithmeticUnderflow)?;
        let vault_balance = ctx.accounts.liquidity_token_account.amount;

        require!(
            vault_balance >= outstanding_liquidity,
            CustomError::LiquidityTreasuryUnderfunded
        );
        require!(
            ctx.accounts.liquidity_token_account.amount >= unlock,
            CustomError::InsufficientTreasuryBalance
        );
        require!(unlock > 0, CustomError::NothingToClaim);

        let mint_decimals = ctx.accounts.token_mint.decimals;

        let cpi_accounts = TransferChecked {
            from: ctx.accounts.liquidity_token_account.to_account_info(),
            mint: ctx.accounts.token_mint.to_account_info(),
            to: ctx.accounts.user_token_account.to_account_info(),
            authority: config.to_account_info(),
        };

        // PDA signer seeds (must match how vesting authority PDA was derived)
        let bump = ctx.bumps.config;
        let seeds = &[b"sosana-vesting".as_ref(), &[bump]];
        let signer = &[&seeds[..]];

        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
            signer,
        );

        transfer_checked(cpi_ctx, unlock, mint_decimals)?;
        config.liquidity_withdraw = config
            .liquidity_withdraw
            .checked_add(unlock)
            .ok_or(CustomError::ArithmeticOverflow)?;

        config.last_release_at = now;
        config.updated_at = now;
        Ok(())
    }

}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init,
        payer = signer,
        seeds = [b"sosana-vesting"],
        bump,
        space = 8 + std::mem::size_of::<Config>() + 8)]
    pub config: Account<'info, Config>,

    #[account(
        init,
        payer = signer,
        seeds = [b"vesting", config.key().as_ref(), token_mint.key().as_ref()],
        bump,
        token::mint = token_mint,
        token::authority = config,
    )]
    pub vesting_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init,
        payer = signer,
        seeds = [b"sosana-liquidity", config.key().as_ref(), token_mint.key().as_ref()],
        bump,
        token::mint = token_mint,
        token::authority = config,
    )]
    pub liquidity_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(mut)]
    pub token_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}
#[account]
pub struct Config {
    pub owner: Pubkey,
    pub vesting_token_account: Pubkey,
    pub liquidity_token_account: Pubkey,
    pub liquidity_withdraw_auth: Pubkey,
    pub token_mint: Pubkey,
    pub total: u64,
    pub total_allocated: u64,
    pub total_claimed: u64,
    pub liquidity_total_lock: u64,
    pub liquidity_withdraw: u64,
    pub liquidity_locked: u64,
    pub last_release_at: i64,
    pub start_at: i64,
    pub updated_at: i64,
    pub created_at: i64,
}

#[derive(Accounts)]
pub struct OwnerOnly<'info> {
    #[account(mut, has_one = owner)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct AddInTreasury<'info> {
    #[account(mut, has_one = owner)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(mut)]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut, 
    seeds = [b"vesting", config.key().as_ref(), token_mint.key().as_ref()], 
    bump, token::mint = token_mint, 
    token::authority = config,
    constraint = vesting_token_account.key() == config.vesting_token_account 
            @ CustomError::InvalidTreasuryAccount
    )]
    pub vesting_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub token_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AddLiquidityLocked<'info> {
    #[account(mut, has_one = owner)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(mut)]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut, 
    seeds = [b"sosana-liquidity", config.key().as_ref(), token_mint.key().as_ref()], 
    bump, token::mint = token_mint, 
    token::authority = config,
    constraint = liquidity_token_account.key() == config.liquidity_token_account 
            @ CustomError::InvalidTreasuryAccount
    )]
    pub liquidity_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub token_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UserEntireVesting<'info> {
    #[account(
        init,
        seeds = [b"white-list", signer.key().as_ref()],
        bump,
        payer = signer,
        space = 8 + std::mem::size_of::<UserState>() + 8)]
    pub user_state: Account<'info, UserState>,
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(mut, seeds = [b"sosana-vesting"],bump)]
    pub config: Account<'info, Config>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct UserState {
    pub user: Pubkey,
    pub allocated: u64,
    pub claimed: u64,
    pub last_claim_at: i64,
    pub updated_at: i64,
    pub created_at: i64,
}

#[derive(Accounts)]
pub struct ClaimAirdrop<'info> {
    #[account(
    mut,
    seeds = [b"white-list", user.key().as_ref()],
    bump,
    constraint = user_state.user == user.key() @ CustomError::UnauthorizedOwner)]
    pub user_state: Account<'info, UserState>,
    #[account(
    mut,
    seeds = [b"sosana-vesting"],
    bump,
    constraint = config.token_mint == token_mint.key() @ CustomError::InvalidTokenMint)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(
    mut,
    seeds = [b"vesting", config.key().as_ref(), token_mint.key().as_ref()],
    bump,
    token::mint = token_mint,
    token::authority = config,
    constraint = vesting_token_account.key() == config.vesting_token_account
        @ CustomError::InvalidTreasuryAccount
    )]
    pub vesting_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(mut)]
    pub token_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct WithdrawFromLiquidity<'info> {
    #[account(
    mut,
    seeds = [b"sosana-vesting"],
    bump,
    constraint = config.token_mint == token_mint.key() @ CustomError::InvalidTokenMint)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(
    mut, 
    seeds = [b"sosana-liquidity", config.key().as_ref(), token_mint.key().as_ref()], 
    bump, 
    token::mint = token_mint, 
    token::authority = config,
    constraint = liquidity_token_account.key() == config.liquidity_token_account
        @ CustomError::InvalidTreasuryAccount
    )]
    pub liquidity_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(mut)]
    pub token_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[error_code]
pub enum CustomError {
    #[msg("Unauthorized initializer")]
    UnauthorizedInit,
    #[msg("The token address does not match")]
    TokenMisMatched,
    #[msg("Unauthorized owner action")]
    UnauthorizedOwner,
    #[msg("Start time must be in the future")]
    StartTimeMustBeFuture,
    #[msg("Vesting has not started yet")]
    VestingNotYetStarted,
    #[msg("Vesting has already started")]
    VestingAlreadyStarted,
    #[msg("User is not in the airdrop whitelist.")]
    UserNotInWhitelist,
    #[msg("Already claimed today")]
    AlreadyClaimedToday,
    #[msg("Nothing to claim")]
    NothingToClaim,
    #[msg("Arithmetic overflow")]
    ArithmeticOverflow,
    #[msg("Arithmetic underflow")]
    ArithmeticUnderflow,
    #[msg("Treasury does not have enough balance")]
    InsufficientTreasuryBalance,
    #[msg("Invalid token mint")]
    InvalidTokenMint,
    #[msg("Invalid destination token account")]
    InvalidDestination,
    #[msg("Amount must be greater than zero")]
    InvalidAmount,
    #[msg("Invalid treasury token account")]
    InvalidTreasuryAccount,
    #[msg("Token account does not belong to owner")]
    InvalidOwnerTokenAccount,
    #[msg("Treasury deposit exceeds the maximum allocated vesting amount.")]
    TreasuryAllocationExceeded,
    #[msg("Requested amount exceeds the configured liquidity lock limit.")]
    LiquidityLimitExceeded,
    #[msg("Liquidity withdrawal already executed for today. Only one withdrawal per calendar day (UTC) is allowed.")]
    LiquidityAlreadyWithdrawnToday,
    #[msg("Claim amount exceeds allocated vesting balance")]
    ExceedsAllocation,
    #[msg("Treasury is underfunded relative to promised allocations")]
    TreasuryUnderfunded,

    #[msg(
        "Liquidity treasury underfunded: withdrawal would violate liquidity solvency invariant."
    )]
    LiquidityTreasuryUnderfunded,
}

pub fn get_allocation_for_signer(signer: &Pubkey) -> Option<(u64)> {
    for (address, alloct) in AIRDROP_WHITELIST.iter() {
        if let Ok(pubkey) = Pubkey::from_str(address) {
            if &pubkey == signer {
                return Some((*alloct));
            }
        }
    }
    None
}

// [month, percentage 18 month 100% airdrop]
pub const VESTING_SCHEDULE: [(u8, u8); 18] = [
    (1, 10),
    (2, 8),
    (3, 8),
    (4, 8),
    (5, 8),
    (6, 8),
    (7, 6),
    (8, 6),
    (9, 6),
    (10, 6),
    (11, 6),
    (12, 4),
    (13, 3),
    (14, 3),
    (15, 3),
    (16, 3),
    (17, 2),
    (18, 2),
];

// Liquidity Release Schedule
// Percentage stored in BASIS POINTS (1% = 100)
pub const LIQUIDITY_RELEASE_SCHEDULE: [(u8, u16); 72] = [
    // Months 1–12: 0% (Cliff)
    (1, 0),
    (2, 0),
    (3, 0),
    (4, 0),
    (5, 0),
    (6, 0),
    (7, 0),
    (8, 0),
    (9, 0),
    (10, 0),
    (11, 0),
    (12, 0),
    // Months 13–18: 1.0%
    (13, 100),
    (14, 100),
    (15, 100),
    (16, 100),
    (17, 100),
    (18, 100),
    // Months 19–30: 1.8%
    (19, 180),
    (20, 180),
    (21, 180),
    (22, 180),
    (23, 180),
    (24, 180),
    (25, 180),
    (26, 180),
    (27, 180),
    (28, 180),
    (29, 180),
    (30, 180),
    // Months 31–48: 2.2%
    (31, 220),
    (32, 220),
    (33, 220),
    (34, 220),
    (35, 220),
    (36, 220),
    (37, 220),
    (38, 220),
    (39, 220),
    (40, 220),
    (41, 220),
    (42, 220),
    (43, 220),
    (44, 220),
    (45, 220),
    (46, 220),
    (47, 220),
    (48, 220),
    // Months 49–60: 2.0%
    (49, 200),
    (50, 200),
    (51, 200),
    (52, 200),
    (53, 200),
    (54, 200),
    (55, 200),
    (56, 200),
    (57, 200),
    (58, 200),
    (59, 200),
    (60, 200),
    // Months 61–71: 0.7%
    (61, 70),
    (62, 70),
    (63, 70),
    (64, 70),
    (65, 70),
    (66, 70),
    (67, 70),
    (68, 70),
    (69, 70),
    (70, 70),
    (71, 70),
    // Month 72: Final release
    (72, 110),
];

pub fn calculate_unlocked(start_ts: i64, now_ts: i64, total_alloc: u64) -> Result<u64> {
    if now_ts < start_ts {
        return Ok(0);
    }

    const SECONDS_PER_DAY: i64 = 86400;
    const DAYS_IN_MONTH: i64 = 30;
    const SECONDS_PER_MONTH: i64 = DAYS_IN_MONTH * SECONDS_PER_DAY;

    let elapsed_seconds = now_ts
        .checked_sub(start_ts)
        .ok_or(CustomError::ArithmeticOverflow)?;

    let mut total_unlocked: u64 = 0;

    for (month_index, (_, percent)) in VESTING_SCHEDULE.iter().enumerate() {
        let month_start_sec = (month_index as i64)
            .checked_mul(SECONDS_PER_MONTH)
            .ok_or(CustomError::ArithmeticOverflow)?;

        let month_end_sec = month_start_sec
            .checked_add(SECONDS_PER_MONTH)
            .ok_or(CustomError::ArithmeticOverflow)?;

        if elapsed_seconds < month_start_sec {
            break;
        }

        // tokens allocated for this month
        let month_tokens = (total_alloc as u128)
            .checked_mul(*percent as u128)
            .ok_or(CustomError::ArithmeticOverflow)?
            .checked_div(100)
            .ok_or(CustomError::ArithmeticOverflow)?;

        if elapsed_seconds >= month_end_sec {
            // Full month unlock
            total_unlocked = total_unlocked
                .checked_add(month_tokens as u64)
                .ok_or(CustomError::ArithmeticOverflow)?;
        } else {
            let seconds_into_month = elapsed_seconds
                .checked_sub(month_start_sec)
                .ok_or(CustomError::ArithmeticOverflow)?;

            let days_elapsed_in_month = (seconds_into_month / SECONDS_PER_DAY) + 1;

            let capped_days = days_elapsed_in_month.min(DAYS_IN_MONTH);

            let current_month_unlocked = month_tokens
                .checked_mul(capped_days as u128)
                .ok_or(CustomError::ArithmeticOverflow)?
                .checked_div(DAYS_IN_MONTH as u128)
                .ok_or(CustomError::ArithmeticOverflow)?;

            total_unlocked = total_unlocked
                .checked_add(current_month_unlocked as u64)
                .ok_or(CustomError::ArithmeticOverflow)?;

            break;
        }
    }

    Ok(total_unlocked.min(total_alloc))
}

pub fn calculate_unlocked_liquidity(start_ts: i64, now_ts: i64, total_lock: u64) -> Result<u64> {
    if now_ts <= start_ts || total_lock == 0 {
        return Ok(0);
    }

    const SECONDS_PER_DAY: i64 = 86400;
    const DAYS_IN_MONTH: i64 = 30;

    let elapsed_seconds = now_ts
        .checked_sub(start_ts)
        .ok_or(CustomError::ArithmeticOverflow)?;
    let elapsed_days = elapsed_seconds / SECONDS_PER_DAY;

    let mut unlocked: u64 = 0;

    for (month_index, (_, basis_points)) in LIQUIDITY_RELEASE_SCHEDULE.iter().enumerate() {
        let month_start_day = (month_index as i64) * DAYS_IN_MONTH;
        let month_end_day = month_start_day + DAYS_IN_MONTH;

        if elapsed_days <= month_start_day {
            break;
        }

        // Percentage stored in BASIS POINTS (1% = 100). Total BPS = 10,000
        let month_tokens = (total_lock as u128)
            .checked_mul(*basis_points as u128)
            .ok_or(CustomError::ArithmeticOverflow)?
            / 10_000;

        let effective_end_day = elapsed_days.min(month_end_day);
        let days_in_month_elapsed = (effective_end_day - month_start_day) as u128;

        let daily_unlock = (month_tokens * days_in_month_elapsed) / (DAYS_IN_MONTH as u128);

        unlocked = unlocked
            .checked_add(daily_unlock as u64)
            .ok_or(CustomError::ArithmeticOverflow)?;
    }

    Ok(unlocked.min(total_lock))
}

pub fn same_day(ts1: i64, ts2: i64) -> bool {
    const SECONDS_PER_DAY: i64 = 86_400;

    let day1 = ts1.div_euclid(SECONDS_PER_DAY);
    let day2 = ts2.div_euclid(SECONDS_PER_DAY);

    day1 == day2
}
// Include Decimals
pub const AIRDROP_WHITELIST: [(&str, u64); 35] = [
    //David Track
    (
        "2DLwHmQACnCJa66iFiqHDRm5Soe9z6apNJ3ynAgNFfxV",
        1154608_000_000,
    ),
    (
        "4hFyqJzj44DQJCbtLzAffz6KYarUpiXMNYvQkh4VqmHv",
        1170071_000_000,
    ),
    (
        "6hE8Fu28kKbhvERV6oYSfnHCAQPudVF2hcL2rmf4aqzU",
        1180380_000_000,
    ),
    (
        "EC24Zu2PygY7uQM2QffNCphFrbyG5bJ3gWQKQfMtDeKp",
        1190689_000_000,
    ),
    (
        "4zHV2p8NoM8fbo7zium9JUnm7wnRwkiozxMs1j1pSdkB",
        1190689_000_000,
    ),
    (
        "DM4Y8xecnqBY74TnBJ34ycwqUH1bD6DxJFtUR4yNAXJ2",
        1200998_000_000,
    ),
    (
        "7kiVkhQc4CbQ5MsBvAaWrkPNsnANVei5AcUZ7bCHtviq",
        1092754_000_000,
    ),
    (
        "FbKcb5ELRa5U322hDQdxAAmTxAoxozL3vxxuVn4sEkHF",
        1221616_000_000,
    ),
    (
        "8Fwaj3NDZPovdnfhHJ4tzLek4MrM52u4nYqFGsQSUEpx",
        1231925_000_000,
    ),
    (
        "5m66r6EN2eAkeoBJ4DmMVEqXj5yyK364JtNX5Jd92DoK",
        1221616_000_000,
    ),
    //Mark Ross
    (
        "81VLo3PKEQEMMc76VpgZzsXWjrfqAMdicp8y5VFWCd6C",
        1237080_000_000,
    ),
    (
        "5pwNtmiKdifhdT4AVt8iD2MDqiApLqX7NJL7qXdu4ue9",
        1237080_000_000,
    ),
    (
        "Bfdgf2jsoZU2nE2ZLSqPsrEWviiw1KjCYppWm2nnMmbH",
        1237080_000_000,
    ),
    (
        "DQtXsc9GoDRvXg6wWDpLaTThDsyKBCpFX7K2mPymMZJA",
        1237080_000_000,
    ),
    (
        "8BmTsfxWUW5Y5zhX4yL3asu3rFuA9q61T4XXceTJYRzw",
        1237080_000_000,
    ),
    (
        "Aw5USTK6da7htpCpefMPTRGXkHe4K6ocEz2yBDNDBabT",
        1237080_000_000,
    ),
    // Reggie Sullivan
    (
        "BYWWdCyzkK93rmQRXYkx8anfVW7Gx4geLMPoUYYVMH7T",
        1145443_000_000,
    ),
    (
        "CEZdkqutkhGYzjw69YzkceQNrvvSWnuZuGrW4kbP1Poy",
        1145443_000_000,
    ),
    (
        "9M4pCejcX4cbR3gLRrnFCA9swzPiFh5MNRvxgSFRCQTu",
        1145443_000_000,
    ),
    (
        "q8qwkzARFyxFMMKbimvw14PnZGEZhjFbf5NKhZzs5R1",
        1145443_000_000,
    ),
    //Brian Lyles
    (
        "HEyrZekF4E9RTh8X2xy2hu6ySSQU7eaUQNeFeYqE59jF",
        687266_000_000,
    ),
    (
        "4VhzjfbDhg6eLswR9YDC44pAn5YUz9BfWJ5y5RCRzApd",
        687266_000_000,
    ),
    (
        "EZpu1H6RXtz8ArWn2jG4HHvkoFk8ogaYGCA9KKMb4feW",
        687266_000_000,
    ),
    // Andrew Belofsky
    (
        "Ev8ecr3qgVE8avLTDBGJE1NeeUm8rfYpAt8n5nupmDV",
        515450_000_000,
    ),
    (
        "DHG6r5Tfi9yRyTdkMr84J21Vs6MJfHV2oMFC1dExmRjZ",
        515450_000_000,
    ),
    (
        "G4LEtkdcjUrrZxRzKiTjFZTG3j5MFXZexNqGr3VEgZHU",
        1030900_000_000,
    ),
    //Nicholas Tubach
    (
        "HMtfNQJ9Vt4zvdBjsKt8CKCY7n2RtMjL52oq7Yvr6Xxu",
        137452_000_000,
    ),
    //Keith Lacey
    (
        "56qS4EDh4N8CQdjRYrKqv8jGhAvkLP65iJBTmmabTeg1",
        250368_000_000,
    ),
    //Nelson Boyd
    (
        "2uGuqHoGsoKktcHjp6RzS3vGmeUcPGqSyySxafb4bhab",
        409727_000_000,
    ),
    (
        "5TBXLuZnqtootjg6XtCCf6q9Pe4rTwq4A2hr6h597M9L",
        506627_000_000,
    ),
    //Andrew Fisher
    (
        "3JBVRFeAtYsanDF31VLD5UXudqasiP5CcSwe5REeuzcj",
        916354_000_000,
    ),
    //Melinda Campbell
    (
        "J5NeWHuqL68mMr3TV2adrjcZXFXyuxbSEGvWzMU2aKFV",
        669969_000_000,
    ),
    //Joe Reid
    (
        "AMipkaxEZaF8H5SFw7BABDvf91ugEZ87oCC9Reydgz5A",
        1374532_000_000,
    ),
    //Tom Reeves
    (
        "CJwECkwo8aUTEwWXv87CnyjPUYVK7VY36N77P8ZGHdXM",
        774090_000_000,
    ),
    //Dr. Kenneth Krause
    (
        "G7jPiVJVrci5k7E7Q9K2w8PbYe1scuTZwUkaoi9N4E4x",
        916354_000_000,
    ),
];
