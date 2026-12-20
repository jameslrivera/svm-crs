use svmb_0001_tests::*;
use svmb_support::*;

#[test]
fn authority_can_withdraw() {
    let (mut svm, authority) = deployed();
    let recipient = Keypair::new().pubkey();
    let ix = withdraw_ix(authority.pubkey(), recipient, 5 * SOL, true);
    send(&mut svm, &[ix], &authority, &[]).expect("withdraw");
    assert_eq!(lamports(&svm, &recipient), 5 * SOL);
}

#[test]
fn stranger_vault_lookup_fails() {
    let (mut svm, _authority) = deployed();
    let stranger = funded(&mut svm, SOL);
    let ix = withdraw_ix(stranger.pubkey(), stranger.pubkey(), 5 * SOL, true);
    assert!(send(&mut svm, &[ix], &stranger, &[]).is_err());
}
