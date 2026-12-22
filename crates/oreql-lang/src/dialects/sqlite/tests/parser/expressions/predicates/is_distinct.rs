use super::*;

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

/// IS DISTINCT FROM: null-safe inequality comparison
#[test]
fn sqlite__expr__is_distinct_from__should_parse() {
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

/// IS NOT DISTINCT FROM: null-safe equality comparison
#[test]
fn sqlite__expr__is_not_distinct_from__should_parse() {
  assert_expression!(
    SqliteDialect,
    "a IS NOT DISTINCT FROM b",
    r#"(IsExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordDistinct "DISTINCT")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "b"))"#
  );
}
