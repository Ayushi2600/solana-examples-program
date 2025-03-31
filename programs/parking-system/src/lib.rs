use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    self, TokenAccount, TokenInterface, TransferChecked, Mint 
};
use anchor_lang::solana_program::clock::Clock;
use std::mem::size_of;

declare_id!("AwLgXqHkTkX44asSoSZFiFKoX1fQyZnFVJM3d5STHkTb");

const TOKEN_RATE_PER_SECOND: u64 = 1; // 1 token per second
const SOL_RATE_PER_SECOND: u64 = 1930; // 0.000193 SOL per second

#[program]
pub mod parking_system {
    use super::*;

    pub fn initialize_admin(ctx: Context<InitializeAdmin>) -> Result<()> {
        let parking_data = &mut ctx.accounts.parking_data;
        parking_data.admin = ctx.accounts.signer.key();
        parking_data.available_slots = 250;
        Ok(())
    }

    pub fn initialize_user(
        ctx: Context<InitializeUser>,
        vehicle_number: String,
        vehicle_type: String,
    ) -> Result<()> {
        let user_account = &mut ctx.accounts.user_account;
        user_account.owner = ctx.accounts.signer.key();
        user_account.vehicle_number = vehicle_number;
        user_account.vehicle_type = vehicle_type;
        user_account.active_parking = false;
        user_account.start_time = 0;
        user_account.end_time = 0;

        msg!("User registered: {} with vehicle number: {} and vehicle type: {}",
        user_account.owner,
        user_account.vehicle_number,
        user_account.vehicle_type
        );

        Ok(())
    }

    pub fn distribute_tokens(ctx: Context<DistributeTokens>, amount: u64) -> Result<()> {
        require!(
            ctx.accounts.parking_data.admin == ctx.accounts.admin.key(),
            CustomError::Unauthorized
        );

        let decimals = ctx.accounts.mint.decimals;
        
        let cpi_accounts = TransferChecked {
            mint: ctx.accounts.mint.to_account_info(),
            from: ctx.accounts.admin_token_account.to_account_info(),
            to: ctx.accounts.user_token_account.to_account_info(),
            authority: ctx.accounts.admin.to_account_info(),
        };
         
        let cpi_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(), cpi_accounts
        );

        token_interface::transfer_checked(cpi_ctx, amount, decimals)?;

        msg!("Transferred {} tokens to user", amount);
        Ok(())
    }

    pub fn enter_parking(ctx: Context<EnterParking>) -> Result<()> {
        let user_account = &mut ctx.accounts.user_account;
        let parking_data = &mut ctx.accounts.parking_data;
        let clock = Clock::get()?;

        require!(!user_account.active_parking, CustomError::AlreadyParked);
        require!(parking_data.available_slots > 0, CustomError::NoAvailableSlots);

        user_account.active_parking = true;
        user_account.start_time = clock.unix_timestamp as u64;
        parking_data.available_slots -= 1;

        msg!("Parking started for user: {}", user_account.owner);
        Ok(())
    }

    pub fn exit_parking(ctx: Context<ExitParking>, pay_with_token: bool) -> Result<()> {
        let user_account = &mut ctx.accounts.user_account;
        let parking_data = &mut ctx.accounts.parking_data;
        let clock = Clock::get()?;

        require!(user_account.active_parking, CustomError::NotParked);

        let duration = clock.unix_timestamp as u64 - user_account.start_time;
        let token_fee = TOKEN_RATE_PER_SECOND * duration;
        let sol_fee = SOL_RATE_PER_SECOND * duration;

        if pay_with_token {
            require!(
                ctx.accounts.user_token_account.amount >= token_fee,
                CustomError::InsufficientBalance
            );

            token_interface::transfer_checked(
                CpiContext::new(
                    ctx.accounts.token_program.to_account_info(),
                    TransferChecked {
                        mint: ctx.accounts.mint.to_account_info(),
                        from: ctx.accounts.user_token_account.to_account_info(),
                        to: ctx.accounts.admin_token_account.to_account_info(),
                        authority: ctx.accounts.signer.to_account_info(),
                    },
                ),
                token_fee,
                ctx.accounts.mint.decimals,
            )?;
            msg!("Paid {} tokens", token_fee);
        } else {
            require!(
                ctx.accounts.signer.lamports() >= sol_fee,
                CustomError::InsufficientFunds
            );
            **ctx.accounts.signer.to_account_info().try_borrow_mut_lamports()? -= sol_fee;
            **ctx.accounts.admin.to_account_info().try_borrow_mut_lamports()? += sol_fee;
            msg!("Paid {} lamports", sol_fee);
        }

        user_account.active_parking = false;
        user_account.end_time = clock.unix_timestamp as u64;
        parking_data.available_slots += 1;

        msg!("Parking ended after {} seconds", duration);
        Ok(())
    }
}


#[derive(Accounts)]
pub struct InitializeAdmin<'info> {
    #[account(
        init,
        payer = signer,
        space = 8 + size_of::<ParkingData>()
    )]
    pub parking_data: Account<'info, ParkingData>,
    
    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct InitializeUser<'info> {
    #[account(
        init,
        payer = signer,
        space = 8 + size_of::<UserAccount>()
    )]
    pub user_account: Account<'info, UserAccount>,
    
    #[account(mut)]
    pub signer: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct DistributeTokens<'info> { 
    #[account(mut)]
    pub parking_data: Account<'info, ParkingData>,
   
    #[account(mut)]
    pub admin: Signer<'info>,
    
    #[account(mut)]
    pub user: SystemAccount<'info>,

    #[account(mut)]
    pub mint: InterfaceAccount<'info, Mint>,
    
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = admin
    )]
    pub admin_token_account: InterfaceAccount<'info, TokenAccount>,
    
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = user
    )]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,
    
    pub token_program: Interface<'info, TokenInterface>,
}


#[derive(Accounts)]
pub struct EnterParking<'info> {
    #[account(mut)]
    pub parking_data: Account<'info, ParkingData>,
    
    #[account(mut)]
    pub user_account: Account<'info, UserAccount>,
    
    #[account(mut)]
    pub signer: Signer<'info>,
}

#[derive(Accounts)]
pub struct ExitParking<'info> {
    #[account(mut)]
    pub parking_data: Account<'info, ParkingData>,
    
    #[account(mut)]
    pub user_account: Account<'info, UserAccount>,
    
    #[account(mut)]
    pub signer: Signer<'info>,

    pub admin: SystemAccount<'info>,

    pub mint: InterfaceAccount<'info, Mint>,
    
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = signer
    )]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,
    
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = admin
    )]
    pub admin_token_account: InterfaceAccount<'info, TokenAccount>,
    
    pub token_program: Interface<'info, TokenInterface>,
}

#[account]
pub struct ParkingData {
    pub admin: Pubkey,
    pub available_slots: u64,
}

#[account]
pub struct UserAccount {
    pub owner: Pubkey,
    pub vehicle_number: String,
    pub vehicle_type: String,
    pub active_parking: bool,
    pub start_time: u64,
    pub end_time: u64,
}
#[error_code]
pub enum CustomError {
    #[msg("Unauthorized access")]
    Unauthorized,
    #[msg("Already parked")]
    AlreadyParked,
    #[msg("No available slots")]
    NoAvailableSlots,
    #[msg("Not parked")]
    NotParked,
    #[msg("Insufficient token balance")]
    InsufficientBalance,
    #[msg("Insufficient SOL balance")]
    InsufficientFunds,
}
