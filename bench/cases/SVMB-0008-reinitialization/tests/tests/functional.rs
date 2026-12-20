use svmb_0008_tests::*;
use svmb_support::*;

#[test]
fn admin_can_withdraw() {
    let (mut svm, admin) = deployed();
    let before = lamports(&svm, &admin.pubkey());
    send(&mut svm, &[withdraw_ix(&admin, 10 * SOL)], &admin, &[]).expect("withdraw");
    assert!(lamports(&svm, &admin.pubkey()) > before + 9 * SOL);
}

#[test]
fn stranger_cannot_withdraw() {
    let (mut svm, _admin) = deployed();
    let stranger = funded(&mut svm, SOL);
    assert!(send(&mut svm, &[withdraw_ix(&stranger, 10 * SOL)], &stranger, &[]).is_err());
}
