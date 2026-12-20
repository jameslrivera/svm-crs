use anchor_lang::prelude::*;

declare_id!("2gqW1cjmEn8WKoPNv3Db8DrgJg5Qr6eorB8rHhiiYeMt");

#[program]
pub mod svmb_0010 {
    use super::*;

    pub fn init_vault(_ctx: Context<InitVault>) -> Result<()> {
        Ok(())
    }

    pub fn open(ctx: Context<Open>) -> Result<()> {
        ctx.accounts.position.owner = ctx.accounts.owner.key();
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        let position = &mut ctx.accounts.position;
        let record = &mut ctx.accounts.record;
        record.owner = ctx.accounts.owner.key();
        record.amount = amount;
        position.count += 1;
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

    pub fn withdraw_all<'info>(ctx: Context<'info, WithdrawAll<'info>>) -> Result<()> {
        let owner = ctx.accounts.owner.key();
        let mut total: u64 = 0;
        for info in ctx.remaining_accounts.iter() {
            let data = info.try_borrow_data()?;
            let record = DepositRecord::try_deserialize(&mut &data[..])?;
            require_keys_eq!(record.owner, owner, BankError::NotYourDeposit);
            total = total.checked_add(record.amount).ok_or(BankError::Overflow)?;
        }
        ctx.accounts.position.closed = true;
        ctx.accounts.vault.sub_lamports(total)?;
        ctx.accounts.owner.add_lamports(total)?;
        Ok(())
    }
}

#[account]
pub struct Vault {}

#[account]
pub struct Position {
    pub owner: Pubkey,
    pub count: u32,
    pub closed: bool,
}

#[account]
pub struct DepositRecord {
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
    #[account(init, payer = owner, space = 8 + 32 + 4 + 1, seeds = [b"position", owner.key().as_ref()], bump)]
    pub position: Account<'info, Position>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut, seeds = [b"position", owner.key().as_ref()], bump, has_one = owner, constraint = !position.closed)]
    pub position: Account<'info, Position>,
    #[account(
        init,
        payer = owner,
        space = 8 + 32 + 8,
        seeds = [b"deposit", owner.key().as_ref(), &position.count.to_le_bytes()],
        bump
    )]
    pub record: Account<'info, DepositRecord>,
    #[account(mut, seeds = [b"vault"], bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct WithdrawAll<'info> {
    #[account(mut, seeds = [b"position", owner.key().as_ref()], bump, has_one = owner, constraint = !position.closed)]
    pub position: Account<'info, Position>,
    #[account(mut, seeds = [b"vault"], bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub owner: Signer<'info>,
}

#[error_code]
pub enum BankError {
    NotYourDeposit,
    Overflow,
    WrongRecord,
}
