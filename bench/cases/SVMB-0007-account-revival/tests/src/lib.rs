use anchor_lang::{InstructionData, ToAccountMetas};
use svmb_0007::{accounts, instruction, ID};
use svmb_support::*;

pub fn vault_address() -> Address {
    Address::find_program_address(&[b"vault"], &ID).0
}

pub fn ticket_address(owner: &Address) -> Address {
    Address::find_program_address(&[b"ticket", owner.as_ref()], &ID).0
}

pub fn issue_ix(owner: &Keypair) -> Instruction {
    Instruction {
        program_id: ID,
        accounts: accounts::IssueTicket {
            ticket: ticket_address(&owner.pubkey()),
            owner: owner.pubkey(),
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::IssueTicket {}.data(),
    }
}

pub fn redeem_ix(owner: &Keypair) -> Instruction {
    Instruction {
        program_id: ID,
        accounts: accounts::Redeem {
            vault: vault_address(),
            ticket: ticket_address(&owner.pubkey()),
            owner: owner.pubkey(),
        }
        .to_account_metas(None),
        data: instruction::Redeem {}.data(),
    }
}

pub fn transfer_ix(from: &Address, to: &Address, lamports: u64) -> Instruction {
    let mut data = vec![2, 0, 0, 0];
    data.extend_from_slice(&lamports.to_le_bytes());
    Instruction {
        program_id: anchor_lang::system_program::ID,
        accounts: vec![
            anchor_lang::solana_program::instruction::AccountMeta::new(*from, true),
            anchor_lang::solana_program::instruction::AccountMeta::new(*to, false),
        ],
        data,
    }
}

pub fn deployed() -> LiteSVM {
    let mut svm = setup(ID);
    let funder = funded(&mut svm, 100 * SOL);
    let ix = Instruction {
        program_id: ID,
        accounts: accounts::Initialize {
            vault: vault_address(),
            funder: funder.pubkey(),
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::Initialize { funding: 50 * SOL }.data(),
    };
    send(&mut svm, &[ix], &funder, &[]).expect("initialize");
    svm
}
