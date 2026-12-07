use serde::Deserialize;
use std::collections::HashMap;

#[test]
fn xw4d_various_trailing_comments() {
    #[derive(Debug, Deserialize, PartialEq, Eq, Hash)]
    struct Node {
        x: String,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq, Hash)]
    #[serde(untagged)]
    enum Entry {
        Text(String),
        Strings(Vec<String>),
        Nodes(Vec<Node>),
    }

    let yaml = r#"a: "double
  quotes" # lala
b: plain
 value  # lala
c  : #lala
  d
? # lala
 - seq1
: # lala
 - #lala
  seq2
e:
 &node # lala
 - x: y
block: > # lala
  abcde
"#;

    let parsed: HashMap<Entry, Entry> = serde_yaml_bw::from_str(yaml).unwrap();
    let text = |s: &str| Entry::Text(s.to_owned());
    assert_eq!(
        parsed,
        HashMap::from([
            (text("a"), text("double quotes")),
            (text("b"), text("plain value")),
            (text("c"), text("d")),
            (
                Entry::Strings(vec!["seq1".into()]),
                Entry::Strings(vec!["seq2".into()]),
            ),
            (text("e"), Entry::Nodes(vec![Node { x: "y".into() }])),
            (text("block"), text("abcde\n")),
        ])
    );
}
