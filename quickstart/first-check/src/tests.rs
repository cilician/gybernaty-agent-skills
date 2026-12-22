use super::*;
use serde_json::{Value, json};

#[test]
fn offline_fixture_checks_a_deficit() {
    let (day, answer) = solve(EXAMPLE).unwrap();
    assert_eq!((day, answer), (20809, -25));
    assert_eq!(
        request(day, answer),
        json!({"name":"verify_solution","arguments":{"id":"energy-balance","day":20809,"answer":[-25]}})
    );
    assert!(check(RECEIPT, day).is_ok());
}

#[test]
fn malformed_or_out_of_range_input_fails() {
    for (field, bad) in [
        ("id", json!("different")),
        ("day", json!(20808)),
        ("version", json!(2)),
        ("day", json!(1.5)),
        ("synthetic", json!(false)),
        ("input", json!({})),
        ("answer_format", json!({"fields":["other"]})),
        ("input", json!({"generated_wh":i64::MAX,"used_wh":-1})),
        ("input", json!({"generated_wh":1_000_000_001,"used_wh":0})),
        ("input", json!({"generated_wh":"125","used_wh":100})),
    ] {
        let mut v: Value = serde_json::from_slice(EXAMPLE).unwrap();
        v[field] = bad;
        assert!(solve(&serde_json::to_vec(&v).unwrap()).is_err(), "{field}");
    }
}

#[test]
fn require_matching_unpublished_receipt_without_credit() {
    for (field, bad) in [
        ("id", json!("other")),
        ("version", json!(2)),
        ("day", json!(20810)),
        ("correct", json!(false)),
        ("published", json!(true)),
        ("dsp_credit", json!(true)),
        ("credit", json!(true)),
    ] {
        let mut v: Value = serde_json::from_slice(RECEIPT).unwrap();
        v[field] = bad;
        assert!(check(&serde_json::to_vec(&v).unwrap(), 20809).is_err());
        if field != "credit" {
            v.as_object_mut().unwrap().remove(field);
            assert!(check(&serde_json::to_vec(&v).unwrap(), 20809).is_err());
        }
    }
    assert!(check(br#"{"id":"energy-balance","version":1,"day":20809,"correct":true,"published":true,"published":false,"dsp_credit":false}"#,20809).is_err());
}

#[test]
fn reject_redirect_and_oversized_body() {
    assert_eq!(body(b"{}\n200").unwrap(), b"{}");
    for status in ["301", "307", "404", "500", "000"] {
        assert!(body(format!("{{}}\n{status}").as_bytes()).is_err());
    }
    let mut huge = vec![b' '; MAX + 1];
    huge.extend(b"\n200");
    assert!(body(&huge).is_err());
}
