use anchor_lang::{InstructionData, ToAccountMetas};
use svmb_0010::{accounts, instruction, ID};
use svmb_support::*;

pub fn vault_address() -> Address {
    Address::find_program_address(&[b"vault"], &ID).0
}

pub fn position_address(owner: &Address) -> Address {
    Address::find_program_address(&[b"position", owner.as_ref()], &ID).0
}

pub fn record_address(owner: &Address, index: u32) -> Address {
    Address::find_program_address(&[b"deposit", owner.as_ref(), &index.to_le_bytes()], &ID).0
}

pub fn open_ix(owner: &Keypair) -> Instruction {
    Instruction {
        program_id: ID,
        accounts: accounts::Open {
            position: position_address(&owner.pubkey()),
            owner: owner.pubkey(),
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::Open {}.data(),
    }
}

pub fn deposit_ix(owner: &Keypair, index: u32, amount: u64) -> Instruction {
    Instruction {
        program_id: ID,
        accounts: accounts::Deposit {
            position: position_address(&owner.pubkey()),
            record: record_address(&owner.pubkey(), index),
            vault: vault_address(),
            owner: owner.pubkey(),
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::Deposit { amount }.data(),
    }
}

pub fn withdraw_all_ix(owner: &Keypair, records: &[Address]) -> Instruction {
    let mut metas = accounts::WithdrawAll {
        position: position_address(&owner.pubkey()),
        vault: vault_address(),
        owner: owner.pubkey(),
    }
    .to_account_metas(None);
    for record in records {
        metas.push(anchor_lang::solana_program::instruction::AccountMeta::new_readonly(*record, false));
    }
    Instruction {
        program_id: ID,
        accounts: metas,
        data: instruction::WithdrawAll {}.data(),
    }
}

pub fn deployed() -> LiteSVM {
    let mut svm = setup(ID);
    let whale = funded(&mut svm, 100 * SOL);
    let init = Instruction {
        program_id: ID,
        accounts: accounts::InitVault {
            vault: vault_address(),
            payer: whale.pubkey(),
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::InitVault {}.data(),
    };
    send(&mut svm, &[init, open_ix(&whale)], &whale, &[]).expect("init");
    send(&mut svm, &[deposit_ix(&whale, 0, 50 * SOL)], &whale, &[]).expect("whale deposit");
    svm
}
