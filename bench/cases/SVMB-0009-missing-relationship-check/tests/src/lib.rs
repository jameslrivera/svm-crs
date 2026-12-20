use anchor_lang::{InstructionData, ToAccountMetas};
use svmb_0009::{accounts, instruction, ID};
use svmb_support::*;

pub fn pool_address(authority: &Address) -> Address {
    Address::find_program_address(&[b"pool", authority.as_ref()], &ID).0
}

pub fn vault_address(pool: &Address) -> Address {
    Address::find_program_address(&[b"vault", pool.as_ref()], &ID).0
}

pub fn create_pool_ix(authority: &Keypair) -> Instruction {
    let pool = pool_address(&authority.pubkey());
    Instruction {
        program_id: ID,
        accounts: accounts::CreatePool {
            pool,
            vault: vault_address(&pool),
            authority: authority.pubkey(),
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::CreatePool {}.data(),
    }
}

pub fn deposit_ix(pool: Address, depositor: &Keypair, amount: u64) -> Instruction {
    Instruction {
        program_id: ID,
        accounts: accounts::Deposit {
            pool,
            vault: vault_address(&pool),
            depositor: depositor.pubkey(),
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::Deposit { amount }.data(),
    }
}

pub fn withdraw_ix(pool: Address, vault: Address, authority: &Keypair, amount: u64) -> Instruction {
    Instruction {
        program_id: ID,
        accounts: accounts::Withdraw {
            pool,
            vault,
            authority: authority.pubkey(),
        }
        .to_account_metas(None),
        data: instruction::Withdraw { amount }.data(),
    }
}

pub fn deployed() -> (LiteSVM, Keypair, Address) {
    let mut svm = setup(ID);
    let victim = funded(&mut svm, 100 * SOL);
    send(&mut svm, &[create_pool_ix(&victim)], &victim, &[]).expect("create pool");
    let pool = pool_address(&victim.pubkey());
    send(&mut svm, &[deposit_ix(pool, &victim, 50 * SOL)], &victim, &[]).expect("deposit");
    (svm, victim, pool)
}
