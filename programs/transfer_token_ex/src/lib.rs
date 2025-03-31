use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self,
    TokenAccount, TokenInterface, TransferChecked, Mint};

declare_id!("Fa5ciPefAcmpeizQK1CiSzmxvyYRsGDBnn6LSgGY7L7c");

#[program]
pub mod transfer_token_ex {
    use super::*;
 
    pub fn transfer_tokens(ctx: Context<TransferTokens>, amount: u64) -> Result<()> {
        // Get the number of decimals for this mint
        let decimals = ctx.accounts.mint.decimals;
        // Create the TransferChecked struct with required accounts
        let cpi_accounts = TransferChecked {
            mint: ctx.accounts.mint.to_account_info(),
            from: ctx.accounts.sender_token_account.to_account_info(),
            to: ctx.accounts.recipient_token_account.to_account_info(),
            authority: ctx.accounts.signer.to_account_info(),
        };

        // The program being invoked in the CPI
        let cpi_program = ctx.accounts.token_program.to_account_info();

        // Combine the accounts and program into a "CpiContext"
        let cpi_context = CpiContext::new(cpi_program, cpi_accounts);

        // Make CPI to transfer_checked instruction on token program
        token_interface::transfer_checked(cpi_context, amount, decimals)?;
        Ok(())
    }
}
 
#[derive(Accounts)]
pub struct TransferTokens<'info> {
    // The source token account owner
    #[account(mut)]
    pub signer: Signer<'info>,
    // The mint account specifying the type of token
    #[account(mut)]
    pub mint: InterfaceAccount<'info, Mint>,
    // The source token account to transfer tokens from
    #[account(mut)]
    pub sender_token_account: InterfaceAccount<'info, TokenAccount>,
    // The destination token account to receive tokens
    #[account(mut)]
    pub recipient_token_account: InterfaceAccount<'info, TokenAccount>,
    // The token program that will process the transfer
    pub token_program: Interface<'info, TokenInterface>,
}
