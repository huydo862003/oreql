use super::*;

#[test]
fn oracle__commands__analyze__should_parse() {
  assert_tree!(
    OracleDialect,
    "ANALYZE t",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
