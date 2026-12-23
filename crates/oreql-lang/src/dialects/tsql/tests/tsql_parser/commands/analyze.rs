use super::*;

#[test]
fn tsql__analyze__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ANALYZE t",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
