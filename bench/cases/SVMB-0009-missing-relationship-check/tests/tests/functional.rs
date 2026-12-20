use svmb_0009_tests::*;
use svmb_support::*;

#[test]
fn authority_withdraws_from_own_pool() {
    let (mut svm, victim, pool) = deployed();
    let before = lamports(&svm, &victim.pubkey());
    send(&mut svm, &[withdraw_ix(pool, vault_address(&pool), &victim, 10 * SOL)], &victim, &[])
        .expect("withdraw");
    assert!(lamports(&svm, &victim.pubkey()) > before + 9 * SOL);
}

#[test]
fn stranger_cannot_use_victim_pool() {
    let (mut svm, _victim, pool) = deployed();
    let stranger = funded(&mut svm, SOL);
    let ix = withdraw_ix(pool, vault_address(&pool), &stranger, 10 * SOL);
    assert!(send(&mut svm, &[ix], &stranger, &[]).is_err());
}
