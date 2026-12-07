use std::collections::BTreeMap;

#[test]
fn yaml_4fj6_nested_implicit_complex_keys() {
    type InnerMap = BTreeMap<Vec<Vec<String>>, String>;
    type OuterKey = (String, (InnerMap, String));

    let y = r#"---
[
  [ a, [ [[b,c]]: d, e]]: 23
]
"#;
    let parsed: Vec<BTreeMap<OuterKey, i32>> =
        serde_yaml_bw::from_str(y).expect("failed to parse nested implicit complex keys");

    let inner_key = vec![vec!["b".to_owned(), "c".to_owned()]];
    let inner_map = BTreeMap::from([(inner_key, "d".to_owned())]);
    let outer_key = ("a".to_owned(), (inner_map, "e".to_owned()));
    assert_eq!(parsed, vec![BTreeMap::from([(outer_key, 23)])]);
}
