use serde_json::Value;
use std::collections::BTreeMap;

#[test]
#[ignore]
fn yaml_x38w_aliases_in_flow_objects_with_complex_keys() -> anyhow::Result<()> {
    let y = r#"{ &a [a, &b b]: *b, *a : [c, *b, d]}"#;

    // Use BTreeMap<Vec<String>, serde_json::Value> to allow complex (sequence) keys
    // and heterogeneous values (scalar first, then sequence overriding it).
    let map: BTreeMap<Vec<String>, Value> = serde_yaml_bw::from_str(y)?;

    assert_eq!(
        map.len(),
        1,
        "duplicate complex keys should collapse to one entry (last wins)"
    );

    let key = vec!["a".to_string(), "b".to_string()];
    let val = map.get(&key).expect("expected key [a, b]");
    let arr = val
        .as_array()
        .expect("final value should be a sequence after override");
    let got: Vec<String> = arr
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    assert_eq!(got, vec!["c", "b", "d"]);
    Ok(())
}

#[test]
fn yaml_x38w_aliases_with_distinct_complex_keys() {
    #[derive(Debug, serde::Deserialize, PartialEq)]
    #[serde(untagged)]
    enum Entry {
        Scalar(String),
        Sequence(Vec<String>),
    }

    let yaml = "{ &a [a, &b b]: *b, [c, *b, d]: *a }";
    let entries: BTreeMap<Vec<String>, Entry> = serde_yaml_bw::from_str(yaml).unwrap();
    assert_eq!(
        entries,
        BTreeMap::from([
            (vec!["a".into(), "b".into()], Entry::Scalar("b".into())),
            (
                vec!["c".into(), "b".into(), "d".into()],
                Entry::Sequence(vec!["a".into(), "b".into()])
            ),
        ])
    );
}
