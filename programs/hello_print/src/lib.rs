use anchor_lang::prelude::*;

declare_id!("HDzrV1MLtQ7aYwu92YYQFzUf895GoFsJyUmhKZTnrifq");

#[program]
pub mod hello_print {
    use super::*;

    pub fn hello(_ctx: Context<Hello>) -> Result<()> {
        msg!("Hello, Solana!");

        msg!("Our program's Program ID: {}", &id());

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Hello {}
