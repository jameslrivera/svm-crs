use std::path::PathBuf;

pub use litesvm::LiteSVM;
pub use solana_account::Account;
pub use solana_address::Address;
pub use solana_instruction::Instruction;
pub use solana_keypair::Keypair;
pub use solana_signer::Signer;
use solana_transaction::Transaction;

pub const SOL: u64 = 1_000_000_000;

pub fn program_path() -> PathBuf {
    let path = std::env::var("SVMB_PROGRAM_SO")
        .expect("SVMB_PROGRAM_SO must point to the compiled program");
    PathBuf::from(path)
}

pub fn helper_path(lib_name: &str) -> PathBuf {
    let dir = std::env::var("SVMB_SBF_DIR").expect("SVMB_SBF_DIR must point to the build output");
    PathBuf::from(dir).join(format!("{lib_name}.so"))
}

pub fn setup(program_id: Address) -> LiteSVM {
    let mut svm = LiteSVM::new();
    svm.add_program_from_file(program_id, program_path())
        .expect("program loads");
    svm
}

pub fn funded(svm: &mut LiteSVM, lamports: u64) -> Keypair {
    let keypair = Keypair::new();
    svm.airdrop(&keypair.pubkey(), lamports).expect("airdrop");
    keypair
}

pub fn send(
    svm: &mut LiteSVM,
    instructions: &[Instruction],
    payer: &Keypair,
    signers: &[&Keypair],
) -> Result<(), String> {
    let mut all: Vec<&Keypair> = vec![payer];
    all.extend_from_slice(signers);
    let tx = Transaction::new_signed_with_payer(
        instructions,
        Some(&payer.pubkey()),
        &all,
        svm.latest_blockhash(),
    );
    let result = svm.send_transaction(tx).map(|_| ()).map_err(|e| format!("{:?}", e.err));
    svm.expire_blockhash();
    result
}

pub fn lamports(svm: &LiteSVM, address: &Address) -> u64 {
    svm.get_account(address).map(|a| a.lamports).unwrap_or(0)
}

pub fn put_account(svm: &mut LiteSVM, address: Address, owner: Address, data: Vec<u8>) {
    let rent = svm.minimum_balance_for_rent_exemption(data.len());
    svm.set_account(
        address,
        Account {
            lamports: rent,
            data,
            owner,
            executable: false,
            rent_epoch: 0,
        },
    )
    .expect("set account");
}
