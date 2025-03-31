use anchor_lang::prelude::*;
use std::mem::size_of;

declare_id!("CCBuSWEq4X6dyNj8gdYRQoLHcJcPMwwsJLWCTm2VxQCE");

#[program]
pub mod init_and_up_pda {
    use super::*;

    pub fn init_pda(ctx: Context<InitPda>, data: u64) -> Result<()> {
        let pda_account = &mut ctx.accounts.pda_account;
        pda_account.data = data;
        pda_account.bump = ctx.bumps.pda_account;
        msg!("PDA initialized with data: {}", data);
        Ok(())
    }

    pub fn update_pda(ctx: Context<UpdatePda>, new_data: u64) -> Result<()> {
        ctx.accounts.pda_account.data = new_data;
        msg!("PDA data updated to: {}", new_data);
        Ok(())
    }
}

#[account]
pub struct PdaAccount {
    pub data: u64,
    pub bump: u8,
}

#[derive(Accounts)]
pub struct InitPda<'info> {
    #[account(
        init,
        payer = user,
        space = 8 + size_of::<PdaAccount>(),
        seeds = [b"pda-seed", user.key().as_ref()],
        bump
    )]
    pub pda_account: Account<'info, PdaAccount>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdatePda<'info> {
    #[account(
        mut,
        seeds = [b"pda-seed", user.key().as_ref()],
        bump = pda_account.bump
    )]
    pub pda_account: Account<'info, PdaAccount>,
    pub user: Signer<'info>,
}