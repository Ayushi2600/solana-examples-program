use anchor_lang::prelude::*;
use anchor_lang::solana_program::{
    clock::Clock,
    program::invoke,
    system_instruction::transfer,
};

declare_id!("5hUMUFkkYtU3dicSkht14EG37dtVj9vipNwynVUGk7Xp");

pub const ANCHOR_DISCRIMINATOR_SIZE: usize = 8;
pub const LAMPORTS_PER_SOL: u64 = 1_000_000_000;

pub const PARKING_RATE_BIKE: f64 = 0.01;
pub const PARKING_RATE_CAR: f64 = 0.05; 
pub const PARKING_RATE_VAN: f64 = 0.06; 
pub const PARKING_RATE_BUS: f64 = 0.08; 

#[program]
pub mod parking_system {
    use super::*;

    pub fn initialize_admin(ctx: Context<InitializeAdmin>) -> Result<()> {
        let parking_data = &mut ctx.accounts.parking_data;
        parking_data.admin = ctx.accounts.admin.key();
        parking_data.available_slots = 250;
        Ok(())
    }

    pub fn initialize_user(
        ctx: Context<InitializeUser>,
        vehicle_number: String,
        vehicle_type: String,
    ) -> Result<()> {
        let user = &mut ctx.accounts.user;
        user.owner = ctx.accounts.owner.key();
        user.vehicle_number = vehicle_number;
        user.vehicle_type = vehicle_type;
        user.active_parking = false;
        user.start_time = 0;
        user.end_time = 0;
        Ok(())
    }

    pub fn start_parking(ctx: Context<StartParking>) -> Result<()> {
        let user = &mut ctx.accounts.user;
        let parking_data = &mut ctx.accounts.parking_data;
        let clock = Clock::get()?;

        require!(!user.active_parking, CustomError::AlreadyParked);
        require!(parking_data.available_slots > 0, CustomError::NoAvailableSlots);

        user.active_parking = true;
        user.start_time = clock.unix_timestamp as u64;
        user.end_time = 0;
        parking_data.available_slots -= 1;

        msg!("Parking started at time: {}", user.start_time);
        Ok(())
    }


pub fn end_parking(ctx: Context<EndParking>) -> Result<()> {
    let user = &mut ctx.accounts.user;
    let parking_data = &mut ctx.accounts.parking_data;
    let clock = Clock::get()?;
    let admin = &ctx.accounts.admin;

    require!(user.active_parking, CustomError::NotParked);

    user.active_parking = false;
    user.end_time = clock.unix_timestamp as u64;
    parking_data.available_slots += 1;

    // Fetch balances before transaction
    let user_balance_before = ctx.accounts.owner.to_account_info().lamports();
    let admin_balance_before = admin.to_account_info().lamports();

    // Converting seconds to minutes:
    let time_diff_min = (user.end_time - user.start_time) as f64 / 60.0;

    // Determine the parking rate based on vehicle type
    let parking_rate = match user.vehicle_type.as_str() {
        "car" => PARKING_RATE_CAR,
        "bike" => PARKING_RATE_BIKE,
        "bus" => PARKING_RATE_BUS,
        "van" => PARKING_RATE_VAN,
        _ => return Err(CustomError::InvalidVehicleType.into()), // Error handling for unknown types
    };

    let parking_charge = (parking_rate * time_diff_min) / 60.0;
    let parking_charge_lamports = (parking_charge * LAMPORTS_PER_SOL as f64) as u64;

    msg!("Total parking time: {:.2} minutes", time_diff_min);
    msg!("Vehicle Type: {}", user.vehicle_type);
    msg!("Parking fee: {} lamports ({:.6} SOL)", parking_charge_lamports, parking_charge);
    msg!("User balance before payment: {} lamports", user_balance_before);
    msg!("Admin balance before receiving payment: {} lamports", admin_balance_before);

    // Transfer SOL from user to admin
    let transfer_instruction = transfer(
        &user.owner,
        &admin.key(),
        parking_charge_lamports,
    );
    
    invoke(
        &transfer_instruction,
        &[
            ctx.accounts.owner.to_account_info(),
            admin.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;

    // Fetch balances after transaction
    let user_balance_after = ctx.accounts.owner.to_account_info().lamports();
    let admin_balance_after = admin.to_account_info().lamports();

    msg!("User balance after payment: {} lamports", user_balance_after);
    msg!("Admin balance after receiving payment: {} lamports", admin_balance_after);

    Ok(())
}
}

#[derive(Accounts)]
pub struct InitializeAdmin<'info> {
    #[account(
        init, 
        payer = admin, 
        space = ANCHOR_DISCRIMINATOR_SIZE + ParkingData::INIT_SPACE
    )]
    pub parking_data: Account<'info, ParkingData>,

    #[account(mut)]
    pub admin: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct InitializeUser<'info> {
    #[account(
        init, 
        payer = owner, 
        space = ANCHOR_DISCRIMINATOR_SIZE + User::INIT_SPACE
    )]
    pub user: Account<'info, User>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct StartParking<'info> {
    #[account(mut)]
    pub user: Account<'info, User>,

    #[account(mut)]
    pub parking_data: Account<'info, ParkingData>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct EndParking<'info> {
    #[account(mut)]
    pub user: Account<'info, User>,
    
    #[account(mut)]
    pub parking_data: Account<'info, ParkingData>,

    #[account(mut, signer)]
    pub owner: Signer<'info>,

    #[account(mut)]
    pub admin: SystemAccount<'info>, // Admin receives payment

    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct User {
    pub owner: Pubkey,
    #[max_len(20)]
    pub vehicle_number: String,
    #[max_len(10)]
    pub vehicle_type: String,
    pub active_parking: bool,
    pub start_time: u64,
    pub end_time: u64,
}

#[account]
#[derive(InitSpace)]
pub struct ParkingData {
    pub available_slots: u64,
    pub admin: Pubkey,
}

#[error_code]
pub enum CustomError {
    #[msg("User is already parked.")]
    AlreadyParked,
    
    #[msg("No available parking slots.")]
    NoAvailableSlots,
    
    #[msg("User is not parked.")]
    NotParked,

    #[msg("Invalid vehicle type.")]
    InvalidVehicleType,
}
