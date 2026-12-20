use anchor_lang::prelude::*;

declare_id!("9e5nd19z8k6CtL7aRkSK7N7wY84FkjP5wNnhtKZKKj3y");

#[program]
pub mod svmb_0006 {
    use super::*;

    pub fn init_vault(_ctx: Context<InitVault>) -> Result<()> {
        Ok(())
    }

    pub fn open(ctx: Context<Open>) -> Result<()> {
        ctx.accounts.balance.owner = ctx.accounts.owner.key();
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        ctx.accounts.balance.amount = ctx.accounts.balance.amount.checked_add(amount).ok_or(PointsError::Overflow)?;
        anchor_lang::system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                anchor_lang::system_program::Transfer {
                    from: ctx.accounts.owner.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                },
            ),
            amount,
        )
    }

    pub fn transfer_points<'info>(ctx: Context<'info, TransferPoints<'info>>, amount: u64) -> Result<()> {
        let from_info: &AccountInfo<'info> = &ctx.accounts.from;
        let to_info: &AccountInfo<'info> = &ctx.accounts.to;
        let mut from = Account::<Balance>::try_from(from_info)?;
        let mut to = Account::<Balance>::try_from(to_info)?;
        require_keys_eq!(from.owner, ctx.accounts.owner.key(), PointsError::NotOwner);
        from.amount = from.amount.checked_sub(amount).ok_or(PointsError::Insufficient)?;
        to.amount = to.amount.checked_add(amount).ok_or(PointsError::Overflow)?;
        from.exit(&crate::ID)?;
        to.exit(&crate::ID)?;
        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        ctx.accounts.balance.amount = ctx.accounts.balance.amount.checked_sub(amount).ok_or(PointsError::Insufficient)?;
        ctx.accounts.vault.sub_lamports(amount)?;
        ctx.accounts.owner.add_lamports(amount)?;
        Ok(())
    }
}

#[account]
pub struct Vault {}

#[account]
pub struct Balance {
    pub owner: Pubkey,
    pub amount: u64,
}

#[derive(Accounts)]
pub struct InitVault<'info> {
    #[account(init, payer = payer, space = 8, seeds = [b"vault"], bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Open<'info> {
    #[account(init, payer = owner, space = 8 + 32 + 8, seeds = [b"balance", owner.key().as_ref()], bump)]
    pub balance: Account<'info, Balance>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut, seeds = [b"balance", owner.key().as_ref()], bump, has_one = owner)]
    pub balance: Account<'info, Balance>,
    #[account(mut, seeds = [b"vault"], bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct TransferPoints<'info> {
    #[account(mut)]
    pub from: UncheckedAccount<'info>,
    #[account(mut)]
    pub to: UncheckedAccount<'info>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, seeds = [b"balance", owner.key().as_ref()], bump, has_one = owner)]
    pub balance: Account<'info, Balance>,
    #[account(mut, seeds = [b"vault"], bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

#[error_code]
pub enum PointsError {
    NotOwner,
    Insufficient,
    Overflow,
    SameAccount,
}
