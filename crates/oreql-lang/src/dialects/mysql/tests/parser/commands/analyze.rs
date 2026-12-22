use super::*;

#[test]
fn mysql__commands__analyze__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ANALYZE t",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
