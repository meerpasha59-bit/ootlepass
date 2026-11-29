use tari_ootle_transaction::args;
use tari_template_lib_types::{constants::TARI_TOKEN, ComponentAddress};
use tari_template_test_tooling::TemplateTest;

#[test]
fn buy_pass() {
    let mut test = TemplateTest::my_crate();
    let (buyer, proof, secret) = test.create_funded_account();
    let tpl = test.get_template_address("OotlePass");
    let result = test.execute_expect_success(
        test.transaction()
            .call_function(tpl, "new", args![TARI_TOKEN, 100])
            .finish()
            .seal(&secret),
        vec![proof.clone()],
    );
    let _ = (buyer, result);
}
