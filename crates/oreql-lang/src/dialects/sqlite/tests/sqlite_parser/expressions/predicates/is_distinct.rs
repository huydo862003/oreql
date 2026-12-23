use super::*;

#[test]
fn sqlite__is_distinct_from__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "a IS DISTINCT FROM b",
    r#"(IsExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordDistinct "DISTINCT")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn sqlite__is_not_expr__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "a IS NOT b",
    r#"(IsExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (Identifier "b"))"#
  );
}
