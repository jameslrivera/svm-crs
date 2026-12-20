use anchor_lang::{InstructionData, ToAccountMetas};
use svmb_0003::{accounts, instruction, ID};
use svmb_support::*;

pub fn admin_config_address() -> Address {
    Address::find_program_address(&[b"admin"], &ID).0
}

pub fn vault_address() -> Address {
    Address::find_program_address(&[b"vault"], &ID).0
}

pub fn profile_address(user: &Address) -> Address {
    Address::find_program_address(&[b"profile", user.as_ref()], &ID).0
}

pub fn create_profile_ix(user: &Keypair) -> Instruction {
    Instruction {
        program_id: ID,
        accounts: accounts::CreateProfile {
            profile: profile_address(&user.pubkey()),
            user: user.pubkey(),
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::CreateProfile {}.data(),
    }
}

pub fn withdraw_ix(admin_config: Address, admin: &Keypair, amount: u64) -> Instruction {
    Instruction {
        program_id: ID,
        accounts: accounts::Withdraw {
            admin_config,
            vault: vault_address(),
            admin: admin.pubkey(),
        }
        .to_account_metas(None),
        data: instruction::Withdraw { amount }.data(),
    }
}

pub fn deployed() -> (LiteSVM, Keypair) {
    let mut svm = setup(ID);
    let admin = funded(&mut svm, 100 * SOL);
    let ix = Instruction {
        program_id: ID,
        accounts: accounts::Initialize {
            admin_config: admin_config_address(),
            vault: vault_address(),
            admin: admin.pubkey(),
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::Initialize { deposit: 50 * SOL }.data(),
    };
    send(&mut svm, &[ix], &admin, &[]).expect("initialize");
    (svm, admin)
}
