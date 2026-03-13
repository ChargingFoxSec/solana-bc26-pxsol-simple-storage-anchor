use anchor_lang::prelude::*;

declare_id!("8CVceYzWdEKURg8rKUeUcp7AkfwGq11JVJjFtzAXXEmw");

#[program]
pub mod pxsol_simple_storage_anchor {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
