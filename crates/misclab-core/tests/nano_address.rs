use misclab_core::{
    cancel::CancellationToken,
    error::CoreError,
    graph::{executor::GraphExecutor, port::PortValue},
    node::PortMap,
    nodes::default_registry,
    progress::NullSink,
};
use serde_json::{json, Value};

const GENESIS: &str = "nano_3t6k35gi95xu6tergt6p69ck76ogmitsa8mnijtpxm9fkcm736xtoncuohr3";
const GENESIS_KEY: &str = "E89208DD038FBB269987689621D52292AE9C35941A7484756ECCED92A65093BA";
const BURN: &str = "nano_1111111111111111111111111111111111111111111111111111hifc8npp";

fn run(address: &str, p: Value) -> Result<PortMap, CoreError> {
    let inputs: PortMap = [("text".into(), PortValue::Text(address.into()))].into();
    GraphExecutor::run_node(
        &default_registry(),
        "nano_address_inspect",
        &inputs,
        &p,
        &NullSink,
        &CancellationToken::new(),
    )
}
fn info(out: &PortMap) -> &Value {
    let PortValue::Json(v) = &out["json"] else {
        panic!()
    };
    v
}

#[test]
fn genesis_and_burn_addresses_decode_to_their_public_keys() {
    let out = run(GENESIS, json!({})).unwrap();
    assert_eq!(info(&out)["publicKeyHex"], GENESIS_KEY);
    assert_eq!(info(&out)["checksum"], "ad15babf01");
    assert_eq!(info(&out)["valid"], true);
    assert!(matches!(&out["valid"], PortValue::Bool(true)));
    let PortValue::Bytes(key) = &out["bytes"] else {
        panic!()
    };
    assert_eq!(hex::encode_upper(key.as_ref()), GENESIS_KEY);
    let burn = run(BURN, json!({"requireValid":true})).unwrap();
    assert_eq!(info(&burn)["publicKeyHex"], "0".repeat(64));
    assert_eq!(info(&burn)["checksum"], "7c1aa352d6");
}

#[test]
fn legacy_xrb_prefix_and_surrounding_space_give_the_canonical_address() {
    let legacy = format!("  xrb_{}\n", &GENESIS[5..]);
    let out = run(&legacy, json!({})).unwrap();
    assert!(matches!(&out["address"], PortValue::Text(a) if a == GENESIS));
    assert_eq!(info(&out)["prefix"], "xrb_");
    assert_eq!(info(&out)["valid"], true);
}

#[test]
fn a_changed_character_fails_the_checksum_and_strict_mode_refuses_it() {
    let typo = GENESIS.replacen("hr3", "hr4", 1);
    let out = run(&typo, json!({})).unwrap();
    assert_eq!(info(&out)["valid"], false);
    assert_eq!(info(&out)["checksumValid"], false);
    assert!(run(&typo, json!({"requireValid":true})).is_err());
    assert!(run(&typo, json!({"requireValid":"true"})).is_err());
}

#[test]
fn malformed_input_is_rejected() {
    for bad in [
        GENESIS.to_uppercase(),
        GENESIS[..GENESIS.len() - 1].to_owned(),
        format!("{GENESIS}1"),
        GENESIS.replacen("nano_3", "nano_4", 1),
        GENESIS.replacen("nano_", "ban_", 1),
        GENESIS.replacen('k', "l", 1),
        "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa".to_owned(),
    ] {
        assert!(run(&bad, json!({})).is_err(), "{bad}");
    }
}
