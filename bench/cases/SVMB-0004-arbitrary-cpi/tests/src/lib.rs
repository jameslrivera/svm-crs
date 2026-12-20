use anchor_lang::{InstructionData, ToAccountMetas};
use svmb_0004::{accounts, instruction, ID};
use svmb_support::*;

pub fn config_address() -> Address {
    Address::find_program_address(&[b"config"], &ID).0
}

pub fn vault_address() -> Address {
    Address::find_program_address(&[b"vault"], &ID).0
}

pub fn invoice_address(recipient: &Address) -> Address {
    Address::find_program_address(&[b"invoice", recipient.as_ref()], &ID).0
}

pub fn approve_ix(admin: &Keypair, recipient: Address, amount: u64) -> Instruction {
    Instruction {
        program_id: ID,
        accounts: accounts::ApproveInvoice {
            config: config_address(),
            invoice: invoice_address(&recipient),
            recipient,
            admin: admin.pubkey(),
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::ApproveInvoice { amount }.data(),
    }
}

pub fn pay_ix(recipient: Address, payment_program: Address) -> Instruction {
    Instruction {
        program_id: ID,
        accounts: accounts::PayInvoice {
            invoice: invoice_address(&recipient),
            vault: vault_address(),
            recipient,
            system_program: anchor_lang::system_program::ID,
            payment_program,
        }
        .to_account_metas(None),
        data: instruction::PayInvoice {}.data(),
    }
}

pub fn deployed() -> (LiteSVM, Keypair) {
    let mut svm = setup(ID);
    svm.add_program_from_file(svmb_0004_attacker::ID, helper_path("svmb_0004_attacker"))
        .expect("attacker program loads");
    let admin = funded(&mut svm, 100 * SOL);
    let ix = Instruction {
        program_id: ID,
        accounts: accounts::Initialize {
            config: config_address(),
            vault: vault_address(),
            admin: admin.pubkey(),
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
        data: instruction::Initialize { funding: 50 * SOL }.data(),
    };
    send(&mut svm, &[ix], &admin, &[]).expect("initialize");
    (svm, admin)
}
