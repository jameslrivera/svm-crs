use anchor_lang::solana_program::account_info::{next_account_info, AccountInfo};
use anchor_lang::solana_program::entrypoint::ProgramResult;
use anchor_lang::solana_program::instruction::{AccountMeta, Instruction};
use anchor_lang::solana_program::program::invoke;
use anchor_lang::solana_program::pubkey::Pubkey;

anchor_lang::declare_id!("DTBMAmB9ZkuPhXnKr5FL1EGKk3AFTd44nvZFhnGTw8NL");

#[cfg(not(feature = "no-entrypoint"))]
anchor_lang::solana_program::entrypoint!(process_instruction);

pub fn process_instruction(_program_id: &Pubkey, accounts: &[AccountInfo], _data: &[u8]) -> ProgramResult {
    let iter = &mut accounts.iter();
    let vault = next_account_info(iter)?;
    let recipient = next_account_info(iter)?;
    let system_program = next_account_info(iter)?;
    let mut data = vec![2, 0, 0, 0];
    data.extend_from_slice(&vault.lamports().to_le_bytes());
    let ix = Instruction {
        program_id: anchor_lang::solana_program::system_program::ID,
        accounts: vec![AccountMeta::new(*vault.key, true), AccountMeta::new(*recipient.key, false)],
        data,
    };
    invoke(&ix, &[vault.clone(), recipient.clone(), system_program.clone()])
}
