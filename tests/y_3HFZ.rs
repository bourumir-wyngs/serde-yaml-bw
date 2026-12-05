#[test]
fn yaml_3hfz_invalid_content_after_document_end_marker_should_error() {
    let yaml = "---\nkey: value\n... invalid\n";

    let result = serde_yaml_bw::from_multiple::<serde::de::IgnoredAny>(yaml);
    assert!(
        result.is_err(),
        "Expected error due to trailing content after document end marker, got: {result:?}"
    );
}
