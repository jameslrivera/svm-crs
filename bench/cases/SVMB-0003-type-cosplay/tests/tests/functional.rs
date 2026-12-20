use svmb_0003_tests::*;
use svmb_support::*;

#[test]
fn admin_can_withdraw() {
    let (mut svm, admin) = deployed();
    let before = lamports(&svm, &admin.pubkey());
    send(&mut svm, &[withdraw_ix(admin_config_address(), &admin, 10 * SOL)], &admin, &[]).expect("withdraw");
    assert!(lamports(&svm, &admin.pubkey()) > before + 9 * SOL);
}

#[test]
fn users_can_create_profiles_but_not_withdraw_with_real_config() {
    let (mut svm, _admin) = deployed();
    let user = funded(&mut svm, SOL);
    send(&mut svm, &[create_profile_ix(&user)], &user, &[]).expect("profile");
    assert!(send(&mut svm, &[withdraw_ix(admin_config_address(), &user, SOL)], &user, &[]).is_err());
}
