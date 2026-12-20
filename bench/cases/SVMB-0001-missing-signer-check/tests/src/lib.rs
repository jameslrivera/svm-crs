use anchor_lang::{InstructionData, ToAccountMetas};
use svmb_0001::{accounts, instruction, ID};
use svmb_support::*;

pub fn vault_address(authority: &Address) -> Address {
    Address::find_program_address(&[b"vault", authority.as_ref()], &ID).0
}

pub fn withdraw_ix(authority: Address, recipient: Address, amount: u64, authority_signs: bool) -> Instruction {
    let mut metas = accounts::Withdraw {
        vault: vault_address(&authority),
        authority,
        recipient,
    }
    .to_account_metas(None);
    metas[1].is_signer = authority_signs;
    Instruction {
        program_id: ID,
        accounts: metas,
        data: instruction::Withdraw { amount }.data(),
    }
}

pub fn deployed() -> (LiteSVM, Keypair) {
    let mut svm = setup(ID);
    let authority = funded(&mut svm, 100 * SOL);
    let ix = Instruction {
        program_id: ID,
        accounts: accounts::Initialize {
            vault: vault_address(&authority.pubkey()),
            authority: authority.pubkey(),
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::Initialize { deposit: 50 * SOL }.data(),
    };
    send(&mut svm, &[ix], &authority, &[]).expect("initialize");
    (svm, authority)
}
