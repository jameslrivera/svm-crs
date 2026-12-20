use svmb_0005::REWARD;
use svmb_0005_tests::*;
use svmb_support::*;

#[test]
fn user_claims_with_canonical_bump() {
    let mut svm = deployed();
    let user = funded(&mut svm, SOL);
    let canonical = Address::find_program_address(&[b"receipt", user.pubkey().as_ref()], &svmb_0005::ID).1;
    let vault_before = lamports(&svm, &vault_address());
    send(&mut svm, &[claim_ix(&user, canonical)], &user, &[]).expect("claim");
    assert_eq!(lamports(&svm, &vault_address()), vault_before - REWARD);
}

#[test]
fn same_receipt_cannot_claim_twice() {
    let mut svm = deployed();
    let user = funded(&mut svm, SOL);
    let canonical = Address::find_program_address(&[b"receipt", user.pubkey().as_ref()], &svmb_0005::ID).1;
    send(&mut svm, &[claim_ix(&user, canonical)], &user, &[]).expect("claim");
    assert!(send(&mut svm, &[claim_ix(&user, canonical)], &user, &[]).is_err());
}
