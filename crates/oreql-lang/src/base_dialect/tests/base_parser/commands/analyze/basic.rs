use super::*;

#[test]
fn base__analyze__with_table__should_parse() {
  assert_tree!(
    "ANALYZE users",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (TableReference
    (Whitespace " ")
    (Identifier "users")))"#
  );
}
