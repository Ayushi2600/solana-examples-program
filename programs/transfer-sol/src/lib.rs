use anchor_lang::prelude::*;
use anchor_lang::solana_program::{system_instruction, program::invoke};

declare_id!("AuYJrJr8z9v9DWAZHUPJzdeWivSHZHH2xoDSYRnP6u8s");

#[program]
pub mod sol_transfer_cpi {
    use super::*;

    pub fn transfer_sol(ctx: Context<TransferSol>, amount: u64) -> Result<()> {
        let from = &ctx.accounts.from;
        let to = &ctx.accounts.to;

        // Construct the system program transfer instruction
        let transfer_instruction = system_instruction::transfer(
            &from.key(),
            &to.key(),
            amount,
        );

        // Invoke the system program to transfer SOL
        invoke(
            &transfer_instruction,
            &[
                from.to_account_info(),
                to.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
        )?;

        msg!("Transferred {} lamports from {} to {}", amount, from.key(), to.key());

        Ok(())
    }
}

#[derive(Accounts)]
pub struct TransferSol<'info> {
    #[account(mut, signer)]
    pub from: AccountInfo<'info>,

    #[account(mut)]
    pub to: SystemAccount<'info>,
    pub system_program: Program<'info, System>,
}

