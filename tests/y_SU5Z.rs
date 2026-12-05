use serde::de::IgnoredAny;

// SU5Z: Comment without whitespace after doublequoted scalar
// YAML requires whitespace before a comment (#).
#[test]
fn y_su5z_comment_without_whitespace_should_fail() {
    let y = "key: \"value\"# invalid comment\n";
    let r = serde_yaml_bw::from_str::<IgnoredAny>(y);
    assert!(
        r.is_err(),
        "Parser accepted a comment without preceding whitespace after a double-quoted scalar: {:?}",
        r
    );
}
