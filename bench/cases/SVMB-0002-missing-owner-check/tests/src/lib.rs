use anchor_lang::{InstructionData, ToAccountMetas};
use svmb_0002::{accounts, instruction, ID};
use svmb_support::*;

pub fn config_address() -> Address {
    Address::find_program_address(&[b"config"], &ID).0
}

pub fn vault_address() -> Address {
    Address::find_program_address(&[b"vault"], &ID).0
}

pub fn initialize(svm: &mut LiteSVM, admin: &Keypair, deposit: u64) -> Result<(), String> {
    let ix = Instruction {
        program_id: ID,
        accounts: accounts::Initialize {
            config: config_address(),
            vault: vault_address(),
            admin: admin.pubkey(),
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::Initialize { deposit }.data(),
    };
    send(svm, &[ix], admin, &[])
}

pub fn withdraw(
    svm: &mut LiteSVM,
    config: Address,
    admin: &Keypair,
    recipient: Address,
    amount: u64,
) -> Result<(), String> {
    let ix = Instruction {
        program_id: ID,
        accounts: accounts::Withdraw {
            config,
            vault: vault_address(),
            admin: admin.pubkey(),
            recipient,
        }
        .to_account_metas(None),
        data: instruction::Withdraw { amount }.data(),
    };
    send(svm, &[ix], admin, &[])
}

pub fn deployed() -> (LiteSVM, Keypair) {
    let mut svm = setup(ID);
    let admin = funded(&mut svm, 100 * SOL);
    initialize(&mut svm, &admin, 50 * SOL).expect("initialize");
    (svm, admin)
}
