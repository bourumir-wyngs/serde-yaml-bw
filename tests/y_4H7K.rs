// 4H7K: Flow sequence with invalid extra closing bracket — marked fail: true
// Expect parsing to return an error (no panic).
#[test]
fn yaml_4h7k_extra_closing_bracket_should_fail() {
    let y = "---\n[ a, b, c ] ]\n";
    let result = serde_yaml_bw::from_multiple::<serde::de::IgnoredAny>(y);
    assert!(
        result.is_err(),
        "4H7K should fail to parse due to extra closing bracket"
    );
}
