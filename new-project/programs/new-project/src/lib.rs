use anchor_lang::prelude::*;

declare_id!("AQ7a3Pzx1KjquJx7LBjnUX5qHkAr8htRaeJqnKau5x1w");

#[program]
pub mod new_project {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
