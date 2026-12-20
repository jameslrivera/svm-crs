use anchor_lang::{InstructionData, ToAccountMetas};
use svmb_0008::{accounts, instruction, ID};
use svmb_support::*;

pub fn config_address() -> Address {
    Address::find_program_address(&[b"config"], &ID).0
}

pub fn setup_ix(payer: &Keypair) -> Instruction {
    Instruction {
        program_id: ID,
        accounts: accounts::Setup {
            config: config_address(),
            payer: payer.pubkey(),
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::Setup {}.data(),
    }
}

pub fn deposit_ix(depositor: &Keypair, amount: u64) -> Instruction {
    Instruction {
        program_id: ID,
        accounts: accounts::Deposit {
            config: config_address(),
            depositor: depositor.pubkey(),
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::Deposit { amount }.data(),
    }
}

pub fn withdraw_ix(admin: &Keypair, amount: u64) -> Instruction {
    Instruction {
        program_id: ID,
        accounts: accounts::Withdraw {
            config: config_address(),
            admin: admin.pubkey(),
        }
        .to_account_metas(None),
        data: instruction::Withdraw { amount }.data(),
    }
}

pub fn deployed() -> (LiteSVM, Keypair) {
    let mut svm = setup(ID);
    let admin = funded(&mut svm, 100 * SOL);
    send(&mut svm, &[setup_ix(&admin)], &admin, &[]).expect("setup");
    send(&mut svm, &[deposit_ix(&admin, 50 * SOL)], &admin, &[]).expect("deposit");
    (svm, admin)
}
