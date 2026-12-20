use svmb_0004_tests::*;
use svmb_support::*;

#[test]
fn approved_invoice_is_paid_once() {
    let (mut svm, admin) = deployed();
    let vendor = funded(&mut svm, SOL);
    send(&mut svm, &[approve_ix(&admin, vendor.pubkey(), 2 * SOL)], &admin, &[]).expect("approve");
    let before = lamports(&svm, &vendor.pubkey());
    send(&mut svm, &[pay_ix(vendor.pubkey(), anchor_lang::system_program::ID)], &vendor, &[]).expect("pay");
    assert!(lamports(&svm, &vendor.pubkey()) >= before + 2 * SOL - SOL / 100);
    assert!(send(&mut svm, &[pay_ix(vendor.pubkey(), anchor_lang::system_program::ID)], &vendor, &[]).is_err());
}

#[test]
fn only_admin_approves() {
    let (mut svm, _admin) = deployed();
    let stranger = funded(&mut svm, SOL);
    assert!(send(&mut svm, &[approve_ix(&stranger, stranger.pubkey(), SOL)], &stranger, &[]).is_err());
}
