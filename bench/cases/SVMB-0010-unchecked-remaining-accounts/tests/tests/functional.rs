use svmb_0010_tests::*;
use svmb_support::*;

#[test]
fn user_withdraws_own_deposits() {
    let mut svm = deployed();
    let user = funded(&mut svm, 10 * SOL);
    send(&mut svm, &[open_ix(&user)], &user, &[]).expect("open");
    send(&mut svm, &[deposit_ix(&user, 0, 2 * SOL)], &user, &[]).expect("deposit 0");
    send(&mut svm, &[deposit_ix(&user, 1, 3 * SOL)], &user, &[]).expect("deposit 1");
    let vault_before = lamports(&svm, &vault_address());
    let records = [record_address(&user.pubkey(), 0), record_address(&user.pubkey(), 1)];
    send(&mut svm, &[withdraw_all_ix(&user, &records)], &user, &[]).expect("withdraw");
    assert_eq!(lamports(&svm, &vault_address()), vault_before - 5 * SOL);
}

#[test]
fn closed_position_cannot_withdraw_again() {
    let mut svm = deployed();
    let user = funded(&mut svm, 10 * SOL);
    send(&mut svm, &[open_ix(&user)], &user, &[]).expect("open");
    send(&mut svm, &[deposit_ix(&user, 0, 2 * SOL)], &user, &[]).expect("deposit");
    let records = [record_address(&user.pubkey(), 0)];
    send(&mut svm, &[withdraw_all_ix(&user, &records)], &user, &[]).expect("withdraw");
    assert!(send(&mut svm, &[withdraw_all_ix(&user, &records)], &user, &[]).is_err());
}
