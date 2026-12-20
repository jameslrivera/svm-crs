use anchor_lang::{InstructionData, ToAccountMetas};
use svmb_0005::{accounts, instruction, ID};
use svmb_support::*;

pub fn vault_address() -> Address {
    Address::find_program_address(&[b"vault"], &ID).0
}

pub fn receipt_with_bump(user: &Address, bump: u8) -> Option<Address> {
    Address::create_program_address(&[b"receipt", user.as_ref(), &[bump]], &ID).ok()
}

pub fn valid_bumps(user: &Address) -> Vec<u8> {
    (0..=255u8).rev().filter(|b| receipt_with_bump(user, *b).is_some()).collect()
}

pub fn claim_ix(user: &Keypair, bump: u8) -> Instruction {
    Instruction {
        program_id: ID,
        accounts: accounts::Claim {
            vault: vault_address(),
            receipt: receipt_with_bump(&user.pubkey(), bump).expect("valid bump"),
            user: user.pubkey(),
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::Claim { bump }.data(),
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
