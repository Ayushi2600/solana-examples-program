use anchor_lang::prelude::*;
use anchor_spl::{
    //  the Token Interface to interact with SPL Tokens
    token_interface::{
        self, 
        Mint,  // Represents a token mint account
        MintTo,  // CPI struct for minting tokens
        TokenAccount,  // Represents an account that holds tokens
        TokenInterface // Represents the SPL Token program
    },
};

declare_id!("5Pz1tztFPZj8cxoFjQWcfZna5vqaeoRbhr1Gnnij5VKE");

#[program]
pub mod mint_tokens_ex {
    use super::*;
 
    // Mints amount of tokens to a specified Token Account
    pub fn mint_tokens(ctx: Context<MintTokens>, amount: u64) -> Result<()> {
    // Create the MintTo struct with the accounts required for the CPI
        let cpi_accounts = MintTo {
            // The mint account that issues the tokens
            mint: ctx.accounts.mint.to_account_info(),
            // The destination token account that receives the tokens
            to: ctx.accounts.token_account.to_account_info(),
            // The mint authority (signer) that is authorized to mint
            authority: ctx.accounts.signer.to_account_info(),
        };
        // The program being invoked in the CPI
        let cpi_program = ctx.accounts.token_program.to_account_info();

        // Combine the accounts and program into a "CpiContext"
        let cpi_context = CpiContext::new(cpi_program, cpi_accounts);

        // Make CPI to mint_to instruction on the token program
        token_interface::mint_to(cpi_context, amount)?;
        Ok(())
    }
}
 
#[derive(Accounts)]
pub struct MintTokens<'info> {
    // The mint authority
    #[account(mut)]
    pub signer: Signer<'info>,
    // The mint account
    #[account(mut)]
    pub mint: InterfaceAccount<'info, Mint>,
    // The destination token account
    #[account(mut)]
    pub token_account: InterfaceAccount<'info, TokenAccount>,
    // The token program
    pub token_program: Interface<'info, TokenInterface>,
}
