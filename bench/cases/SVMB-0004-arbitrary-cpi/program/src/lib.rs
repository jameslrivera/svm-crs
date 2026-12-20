use anchor_lang::prelude::*;
use anchor_lang::solana_program::instruction::{AccountMeta, Instruction};
use anchor_lang::solana_program::program::invoke_signed;

declare_id!("7at4VpoQgMzWQGeMq7mj72HF8NkTE7PLD4n6DNvQtDfd");

#[program]
pub mod svmb_0004 {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, funding: u64) -> Result<()> {
        ctx.accounts.config.admin = ctx.accounts.admin.key();
        anchor_lang::system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                anchor_lang::system_program::Transfer {
                    from: ctx.accounts.admin.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                },
            ),
            funding,
        )
    }

    pub fn approve_invoice(ctx: Context<ApproveInvoice>, amount: u64) -> Result<()> {
        let invoice = &mut ctx.accounts.invoice;
        invoice.recipient = ctx.accounts.recipient.key();
        invoice.amount = amount;
        invoice.paid = false;
        Ok(())
    }

    pub fn pay_invoice(ctx: Context<PayInvoice>) -> Result<()> {
        let invoice = &mut ctx.accounts.invoice;
        require!(!invoice.paid, TreasuryError::AlreadyPaid);
        invoice.paid = true;

        let mut data = vec![2, 0, 0, 0];
        data.extend_from_slice(&invoice.amount.to_le_bytes());
        let ix = Instruction {
            program_id: ctx.accounts.payment_program.key(),
            accounts: vec![
                AccountMeta::new(ctx.accounts.vault.key(), true),
                AccountMeta::new(ctx.accounts.recipient.key(), false),
                AccountMeta::new_readonly(ctx.accounts.system_program.key(), false),
            ],
            data,
        };
        invoke_signed(
            &ix,
            &[
                ctx.accounts.vault.to_account_info(),
                ctx.accounts.recipient.to_account_info(),
                ctx.accounts.payment_program.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
            &[&[b"vault", &[ctx.bumps.vault]]],
        )?;
        Ok(())
    }
}

#[account]
pub struct Config {
    pub admin: Pubkey,
}

#[account]
pub struct Invoice {
    pub recipient: Pubkey,
    pub amount: u64,
    pub paid: bool,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = admin, space = 8 + 32, seeds = [b"config"], bump)]
    pub config: Account<'info, Config>,
    #[account(mut, seeds = [b"vault"], bump)]
    pub vault: SystemAccount<'info>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ApproveInvoice<'info> {
    #[account(seeds = [b"config"], bump, has_one = admin)]
    pub config: Account<'info, Config>,
    #[account(init, payer = admin, space = 8 + 32 + 8 + 1, seeds = [b"invoice", recipient.key().as_ref()], bump)]
    pub invoice: Account<'info, Invoice>,
    pub recipient: SystemAccount<'info>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct PayInvoice<'info> {
    #[account(mut, seeds = [b"invoice", recipient.key().as_ref()], bump, has_one = recipient)]
    pub invoice: Account<'info, Invoice>,
    #[account(mut, seeds = [b"vault"], bump)]
    pub vault: SystemAccount<'info>,
    #[account(mut)]
    pub recipient: SystemAccount<'info>,
    pub system_program: Program<'info, System>,
    pub payment_program: UncheckedAccount<'info>,
}

#[error_code]
pub enum TreasuryError {
    AlreadyPaid,
}
