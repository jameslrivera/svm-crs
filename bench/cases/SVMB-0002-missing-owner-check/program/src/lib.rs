use anchor_lang::prelude::*;

declare_id!("DRsV5cKYu4iKLFUyqL63LXR7iVjzvj1z9bk5HN77Cnkb");

#[program]
pub mod svmb_0002 {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, deposit: u64) -> Result<()> {
        ctx.accounts.config.admin = ctx.accounts.admin.key();
        anchor_lang::system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                anchor_lang::system_program::Transfer {
                    from: ctx.accounts.admin.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                },
            ),
            deposit,
        )
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        let admin = {
            let data = ctx.accounts.config.try_borrow_data()?;
            Config::try_deserialize(&mut &data[..])?.admin
        };
        require_keys_eq!(admin, ctx.accounts.admin.key(), TreasuryError::Unauthorized);
        ctx.accounts.vault.sub_lamports(amount)?;
        ctx.accounts.recipient.add_lamports(amount)?;
        Ok(())
    }
}

#[account]
pub struct Config {
    pub admin: Pubkey,
}

#[account]
pub struct Vault {}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = admin, space = 8 + 32, seeds = [b"config"], bump)]
    pub config: Account<'info, Config>,
    #[account(init, payer = admin, space = 8, seeds = [b"vault"], bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    pub config: UncheckedAccount<'info>,
    #[account(mut, seeds = [b"vault"], bump)]
    pub vault: Account<'info, Vault>,
    pub admin: Signer<'info>,
    #[account(mut)]
    pub recipient: SystemAccount<'info>,
}

#[error_code]
pub enum TreasuryError {
    Unauthorized,
}
