use super::*;

/// IS DISTINCT FROM: null-safe inequality comparison
#[test]
fn duckdb__expr__is_distinct_from__should_parse() {
  assert_expression!(
    DuckdbDialect,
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
fn duckdb__expr__is_not_distinct_from__should_parse() {
  assert_expression!(
    DuckdbDialect,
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

/// IS TRUE boolean predicate
#[test]
fn duckdb__expr__is_true__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "cond IS TRUE",
    r#"(IsExpression
  (Identifier "cond")
  (Whitespace " ")
  (KeywordIs "IS")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordTrue "TRUE")))"#
  );
}

/// IS FALSE boolean predicate
#[test]
fn duckdb__expr__is_false__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "cond IS FALSE",
    r#"(IsExpression
  (Identifier "cond")
  (Whitespace " ")
  (KeywordIs "IS")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordFalse "FALSE")))"#
  );
}

/// IS UNKNOWN - three-valued logic predicate
#[test]
fn duckdb__expr__is_unknown__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "cond IS UNKNOWN",
    r#"(IsExpression
  (Identifier "cond")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordUnknown "UNKNOWN"))"#
  );
}
