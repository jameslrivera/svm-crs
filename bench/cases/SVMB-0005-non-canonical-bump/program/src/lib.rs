use anchor_lang::prelude::*;

declare_id!("CDKzdnFkcRDZcrFgEGygT47kZCnEcYVVQWhoGUSe3WYy");

pub const REWARD: u64 = 1_000_000_000;

#[program]
pub mod svmb_0005 {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, funding: u64) -> Result<()> {
        anchor_lang::system_program::transfer(
            CpiContext::new(
                ctx.accounts.system_program.key(),
                anchor_lang::system_program::Transfer {
                    from: ctx.accounts.funder.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                },
            ),
            funding,
        )
    }

    pub fn claim(ctx: Context<Claim>, bump: u8) -> Result<()> {
        let user = ctx.accounts.user.key();
        let expected = Pubkey::create_program_address(&[b"receipt", user.as_ref(), &[bump]], &crate::ID)
            .map_err(|_| AirdropError::BadReceipt)?;
        require_keys_eq!(ctx.accounts.receipt.key(), expected, AirdropError::BadReceipt);
        require!(ctx.accounts.receipt.lamports() == 0, AirdropError::AlreadyClaimed);

        let space = 8;
        let rent = Rent::get()?.minimum_balance(space);
        anchor_lang::system_program::create_account(
            CpiContext::new_with_signer(
                ctx.accounts.system_program.key(),
                anchor_lang::system_program::CreateAccount {
                    from: ctx.accounts.user.to_account_info(),
                    to: ctx.accounts.receipt.to_account_info(),
                },
                &[&[b"receipt", user.as_ref(), &[bump]]],
            ),
            rent,
            space as u64,
            &crate::ID,
        )?;

        ctx.accounts.vault.sub_lamports(REWARD)?;
        ctx.accounts.user.add_lamports(REWARD)?;
        Ok(())
    }
}

#[account]
pub struct Vault {}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = funder, space = 8, seeds = [b"vault"], bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub funder: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Claim<'info> {
    #[account(mut, seeds = [b"vault"], bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub receipt: UncheckedAccount<'info>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[error_code]
pub enum AirdropError {
    BadReceipt,
    AlreadyClaimed,
}
