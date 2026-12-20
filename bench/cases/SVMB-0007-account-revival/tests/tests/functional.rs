use svmb_0007::REWARD;
use svmb_0007_tests::*;
use svmb_support::*;

#[test]
fn holder_redeems_once() {
    let mut svm = deployed();
    let holder = funded(&mut svm, SOL);
    send(&mut svm, &[issue_ix(&holder)], &holder, &[]).expect("issue");
    let vault_before = lamports(&svm, &vault_address());
    send(&mut svm, &[redeem_ix(&holder)], &holder, &[]).expect("redeem");
    assert_eq!(lamports(&svm, &vault_address()), vault_before - REWARD);
    assert_eq!(lamports(&svm, &ticket_address(&holder.pubkey())), 0);
}

#[test]
fn redeemed_ticket_cannot_be_redeemed_in_a_later_transaction() {
    let mut svm = deployed();
    let holder = funded(&mut svm, SOL);
    send(&mut svm, &[issue_ix(&holder)], &holder, &[]).expect("issue");
    send(&mut svm, &[redeem_ix(&holder)], &holder, &[]).expect("redeem");
    assert!(send(&mut svm, &[redeem_ix(&holder)], &holder, &[]).is_err());
}
