use anchor_lang::prelude::*;

declare_id!("7BhXe6wP7qMaWnB46H438hYrm1h4TZeitvLNADnv8F2p");

#[program]
pub mod svmb_0009 {
    use super::*;

    pub fn create_pool(ctx: Context<CreatePool>) -> Result<()> {
        let pool = &mut ctx.accounts.pool;
        pool.authority = ctx.accounts.authority.key();
        pool.vault = ctx.accounts.vault.key();
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        anchor_lang::system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                anchor_lang::system_program::Transfer {
                    from: ctx.accounts.depositor.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                },
            ),
            amount,
        )
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        ctx.accounts.vault.sub_lamports(amount)?;
        ctx.accounts.authority.add_lamports(amount)?;
        Ok(())
    }
}

#[account]
pub struct Pool {
    pub authority: Pubkey,
    pub vault: Pubkey,
}

#[account]
pub struct Vault {}

#[derive(Accounts)]
pub struct CreatePool<'info> {
    #[account(init, payer = authority, space = 8 + 64, seeds = [b"pool", authority.key().as_ref()], bump)]
    pub pool: Account<'info, Pool>,
    #[account(init, payer = authority, space = 8, seeds = [b"vault", pool.key().as_ref()], bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(has_one = vault)]
    pub pool: Account<'info, Pool>,
    #[account(mut)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub depositor: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(has_one = authority)]
    pub pool: Account<'info, Pool>,
    #[account(mut)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub authority: Signer<'info>,
}
