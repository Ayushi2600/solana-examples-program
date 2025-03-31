use anchor_lang::prelude::*;
use anchor_spl::
{
    associated_token::
    {
        get_associated_token_address, //A helper function that computes the Associated Token Account (ATA) address
        AssociatedToken //The program that creates and manages ATAs
    },
    token::
    {
        Mint, //Represents an SPL Token Mint Account
        Token //Represents the SPL Token Program
    }
};

declare_id!("7sYeHUw43hndFkXVRst4f1JSeSN6c8LbVAuEUUQQbmGc");

#[program]
pub mod find_ata {
    use super::*;

    pub fn get_ata(ctx: Context<FindATA>) -> Result<()> {
        let associated_address = get_associated_token_address(&ctx.accounts.owner.key(), &ctx.accounts.mint.key());
        msg!("Associated Token Address: {}", associated_address);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct FindATA<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    pub mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub associated_token_program: Program<'info,AssociatedToken>,
}

