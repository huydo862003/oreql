use super::*;

/// Trino supports ANALYZE to collect table statistics
#[test]
fn trino__commands__analyze__should_parse() {
  assert_tree!(
    TrinoDialect,
    "ANALYZE t",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
