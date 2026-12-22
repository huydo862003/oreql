use super::*;

/// IS DISTINCT FROM: null-safe inequality comparison
#[test]
fn postgres__expr__is_distinct_from__should_parse() {
  assert_expression!(
    PostgresDialect,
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
fn postgres__expr__is_not_distinct_from__should_parse() {
  assert_expression!(
    PostgresDialect,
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

/// IS DISTINCT FROM with NULL
#[test]
fn postgres__expr__is_distinct_from_null__should_parse() {
  assert_expression!(
    PostgresDialect,
    "col IS DISTINCT FROM NULL",
    r#"(IsExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordDistinct "DISTINCT")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}
