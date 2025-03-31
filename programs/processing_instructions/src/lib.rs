use anchor_lang::prelude::*;

declare_id!("EP52HGs4XxdAg88BPubVHtUVLNetoAY6HZragsG2uhUr");

#[program]

pub mod processing_instructions {
    use super::*;

    pub fn go_to_park(_ctx: Context<Park>, name: String, height: u32) -> Result<()> {
        msg!("Welcome to the park, {}!", name);
        if height > 5 {
            msg!("You are tall enough to ride this ride. Congratulations.");
        } else {
            msg!("You are NOT tall enough to ride this ride. Sorry mate.");
        };

        Ok(())
    }
}