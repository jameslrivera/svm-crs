use anchor_lang::prelude::*;

declare_id!("CFX2dHFFJVLBEYoBQHYC9iartoE6r9AkCmFLV9qCySUM");

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct AdminConfig {
    pub admin: Pubkey,
}

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct Profile {
    pub authority: Pubkey,
}

fn create_raw<'info>(
    payer: &Signer<'info>,
    target: &UncheckedAccount<'info>,
    system_program: &Program<'info, System>,
    seeds: &[&[u8]],
    bytes: Vec<u8>,
) -> Result<()> {
    let rent = Rent::get()?.minimum_balance(bytes.len());
    anchor_lang::system_program::create_account(
        CpiContext::new_with_signer(
            system_program.key(),
            anchor_lang::system_program::CreateAccount {
                from: payer.to_account_info(),
                to: target.to_account_info(),
            },
            &[seeds],
        ),
        rent,
        bytes.len() as u64,
        &crate::ID,
    )?;
    target.try_borrow_mut_data()?.copy_from_slice(&bytes);
    Ok(())
}

#[program]
pub mod svmb_0003 {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, deposit: u64) -> Result<()> {
        let bump = ctx.bumps.admin_config;
        let bytes = anchor_lang::prelude::borsh::to_vec(&AdminConfig { admin: ctx.accounts.admin.key() })?;
        create_raw(&ctx.accounts.admin, &ctx.accounts.admin_config, &ctx.accounts.system_program, &[b"admin", &[bump]], bytes)?;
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

    pub fn create_profile(ctx: Context<CreateProfile>) -> Result<()> {
        let bump = ctx.bumps.profile;
        let user = ctx.accounts.user.key();
        let bytes = anchor_lang::prelude::borsh::to_vec(&Profile { authority: user })?;
        create_raw(&ctx.accounts.user, &ctx.accounts.profile, &ctx.accounts.system_program, &[b"profile", user.as_ref(), &[bump]], bytes)
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        let info = &ctx.accounts.admin_config;
        require_keys_eq!(*info.owner, crate::ID, BankError::WrongOwner);
        let config = AdminConfig::try_from_slice(&info.try_borrow_data()?)?;
        require_keys_eq!(config.admin, ctx.accounts.admin.key(), BankError::Unauthorized);
        ctx.accounts.vault.sub_lamports(amount)?;
        ctx.accounts.admin.add_lamports(amount)?;
        Ok(())
    }
}

#[account]
pub struct Vault {}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut, seeds = [b"admin"], bump)]
    pub admin_config: UncheckedAccount<'info>,
    #[account(init, payer = admin, space = 8, seeds = [b"vault"], bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CreateProfile<'info> {
    #[account(mut, seeds = [b"profile", user.key().as_ref()], bump)]
    pub profile: UncheckedAccount<'info>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    pub admin_config: UncheckedAccount<'info>,
    #[account(mut, seeds = [b"vault"], bump)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub admin: Signer<'info>,
}

#[error_code]
pub enum BankError {
    WrongOwner,
    Unauthorized,
}
