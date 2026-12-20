use svmb_0002_tests::*;
use svmb_support::*;

#[test]
fn admin_can_withdraw() {
    let (mut svm, admin) = deployed();
    let recipient = Keypair::new().pubkey();
    withdraw(&mut svm, config_address(), &admin, recipient, 5 * SOL).expect("withdraw");
    assert_eq!(lamports(&svm, &recipient), 5 * SOL);
}

#[test]
fn stranger_cannot_withdraw_with_real_config() {
    let (mut svm, _admin) = deployed();
    let stranger = funded(&mut svm, SOL);
    let before = lamports(&svm, &vault_address());
    assert!(withdraw(&mut svm, config_address(), &stranger, stranger.pubkey(), 5 * SOL).is_err());
    assert_eq!(lamports(&svm, &vault_address()), before);
}
