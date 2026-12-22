use super::*;

/// IS DISTINCT FROM: null-safe inequality comparison
#[test]
fn clickhouse__expr__is_distinct_from__should_parse() {
  assert_expression!(
    ClickhouseDialect,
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

/// IS TRUE boolean predicate
#[test]
fn clickhouse__expr__is_true__should_parse() {
  assert_expression!(
    ClickhouseDialect,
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
fn clickhouse__expr__is_false__should_parse() {
  assert_expression!(
    ClickhouseDialect,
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
