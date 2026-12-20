use anchor_lang::prelude::*;

declare_id!("9eCQ7dx1pmGMAKYw1Axs7LNyPpBeVjgtCd2F2RTcteCC");

pub const REWARD: u64 = 1_000_000_000;

#[program]
pub mod svmb_0007 {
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

    pub fn issue_ticket(ctx: Context<IssueTicket>) -> Result<()> {
        ctx.accounts.ticket.owner = ctx.accounts.owner.key();
        Ok(())
    }

    pub fn redeem(ctx: Context<Redeem>) -> Result<()> {
        ctx.accounts.vault.sub_lamports(REWARD)?;
        ctx.accounts.owner.add_lamports(REWARD)?;
        let rent = ctx.accounts.ticket.get_lamports();
        ctx.accounts.ticket.sub_lamports(rent)?;
        ctx.accounts.owner.add_lamports(rent)?;
        Ok(())
    }
}

#[account]
pub struct Vault {}

#[account]
pub struct Ticket {
    pub owner: Pubkey,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = funder, space = 8, seeds = [b"vault"], bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub funder: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct IssueTicket<'info> {
    #[account(init, payer = owner, space = 8 + 32, seeds = [b"ticket", owner.key().as_ref()], bump)]
    pub ticket: Account<'info, Ticket>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Redeem<'info> {
    #[account(mut, seeds = [b"vault"], bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut, seeds = [b"ticket", owner.key().as_ref()], bump, has_one = owner)]
    pub ticket: Account<'info, Ticket>,
    #[account(mut)]
    pub owner: Signer<'info>,
}
