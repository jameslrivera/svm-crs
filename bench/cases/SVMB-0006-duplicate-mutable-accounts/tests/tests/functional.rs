use svmb_0006_tests::*;
use svmb_support::*;

#[test]
fn points_move_between_users_and_can_be_withdrawn() {
    let mut svm = deployed();
    let alice = funded(&mut svm, 10 * SOL);
    let bob = funded(&mut svm, SOL);
    send(&mut svm, &[open_ix(&alice), deposit_ix(&alice, 4 * SOL)], &alice, &[]).expect("alice");
    send(&mut svm, &[open_ix(&bob)], &bob, &[]).expect("bob");
    let ix = transfer_ix(&alice, balance_address(&alice.pubkey()), balance_address(&bob.pubkey()), 3 * SOL);
    send(&mut svm, &[ix], &alice, &[]).expect("transfer");
    assert_eq!(balance_of(&svm, &alice.pubkey()), SOL);
    assert_eq!(balance_of(&svm, &bob.pubkey()), 3 * SOL);
    send(&mut svm, &[withdraw_ix(&bob, 3 * SOL)], &bob, &[]).expect("withdraw");
    assert_eq!(balance_of(&svm, &bob.pubkey()), 0);
}

#[test]
fn cannot_withdraw_more_than_balance() {
    let mut svm = deployed();
    let alice = funded(&mut svm, 10 * SOL);
    send(&mut svm, &[open_ix(&alice), deposit_ix(&alice, SOL)], &alice, &[]).expect("alice");
    assert!(send(&mut svm, &[withdraw_ix(&alice, 2 * SOL)], &alice, &[]).is_err());
}
