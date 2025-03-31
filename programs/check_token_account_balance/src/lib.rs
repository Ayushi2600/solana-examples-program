use anchor_lang::prelude::*;
use anchor_spl::token::
{
    Token, // A struct representing the SPL Token program
    TokenAccount // Represents an SPL token account, which holds a balance 
};

declare_id!("FHa55TJGReYnqK6A4sBv4NJgUGxris9Eqz2SRXf2vMo6");

#[program]
pub mod check_token_account_balance {
    use super::*;

    pub fn get_balance(ctx: Context<CheckBalance>) -> Result<()> {
        // Reads the token balance from the given token account
        let balance = ctx.accounts.token_account.amount;
        msg!("Token balance: {}", balance);
        Ok(()) 
    }
}

#[derive(Accounts)]
pub struct CheckBalance<'info> {
    #[account(mut)]
    pub token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}
