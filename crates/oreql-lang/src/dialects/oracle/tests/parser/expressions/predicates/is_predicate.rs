use super::*;

/// IS DISTINCT FROM: null-safe inequality comparison
#[test]
fn oracle__expr__is_distinct_from__should_parse() {
  assert_expression!(
    OracleDialect,
    "a IS DISTINCT FROM b",
    r#"(IsExpression
  (KeywordA "a")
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

/// IS TRUE boolean predicate (Oracle 23c+)
#[test]
fn oracle__expr__is_true__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__expr__is_false__should_parse() {
  assert_expression!(
    OracleDialect,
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
