use super::*;

#[test]
fn sqlite__analyze__deep_qualified__should_parse() {
  assert_tree!(
    SqliteDialect,
    "ANALYZE main.users",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (DotExpression
    (Whitespace " ")
    (Identifier "main")
    (Dot ".")
    (Identifier "users")))"#
  );
}

#[test]
fn sqlite__analyze__table_only__should_parse() {
  assert_tree!(
    SqliteDialect,
    "ANALYZE orders",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "orders"))"#
  );
}

#[test]
fn sqlite__analyze__no_target__should_parse() {
  assert_tree!(
    SqliteDialect,
    "ANALYZE",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE"))"#
  );
}

#[test]
fn sqlite__analyze__quoted_identifier__should_parse() {
  assert_tree!(
    SqliteDialect,
    "ANALYZE \"my_table\"",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "\"my_table\""))"#
  );
}
