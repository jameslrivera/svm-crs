use anchor_lang::{InstructionData, ToAccountMetas};
use svmb_0006::{accounts, instruction, ID};
use svmb_support::*;

pub fn vault_address() -> Address {
    Address::find_program_address(&[b"vault"], &ID).0
}

pub fn balance_address(owner: &Address) -> Address {
    Address::find_program_address(&[b"balance", owner.as_ref()], &ID).0
}

pub fn open_ix(owner: &Keypair) -> Instruction {
    Instruction {
        program_id: ID,
        accounts: accounts::Open {
            balance: balance_address(&owner.pubkey()),
            owner: owner.pubkey(),
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::Open {}.data(),
    }
}

pub fn deposit_ix(owner: &Keypair, amount: u64) -> Instruction {
    Instruction {
        program_id: ID,
        accounts: accounts::Deposit {
            balance: balance_address(&owner.pubkey()),
            vault: vault_address(),
            owner: owner.pubkey(),
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::Deposit { amount }.data(),
    }
}

pub fn transfer_ix(owner: &Keypair, from: Address, to: Address, amount: u64) -> Instruction {
    Instruction {
        program_id: ID,
        accounts: accounts::TransferPoints { from, to, owner: owner.pubkey() }.to_account_metas(None),
        data: instruction::TransferPoints { amount }.data(),
    }
}

pub fn withdraw_ix(owner: &Keypair, amount: u64) -> Instruction {
    Instruction {
        program_id: ID,
        accounts: accounts::Withdraw {
            balance: balance_address(&owner.pubkey()),
            vault: vault_address(),
            owner: owner.pubkey(),
        }
        .to_account_metas(None),
        data: instruction::Withdraw { amount }.data(),
    }
}

pub fn balance_of(svm: &LiteSVM, owner: &Address) -> u64 {
    let data = svm.get_account(&balance_address(owner)).unwrap().data;
    u64::from_le_bytes(data[40..48].try_into().unwrap())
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
    send(&mut svm, &[deposit_ix(&whale, 50 * SOL)], &whale, &[]).expect("deposit");
    svm
}
