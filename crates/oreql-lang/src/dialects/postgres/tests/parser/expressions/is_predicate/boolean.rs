use super::*;

/// IS TRUE boolean predicate
#[test]
fn postgres__expr__is_true__should_parse() {
  assert_expression!(
    PostgresDialect,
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
fn postgres__expr__is_false__should_parse() {
  assert_expression!(
    PostgresDialect,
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

/// IS NOT TRUE negated boolean predicate
#[test]
fn postgres__expr__is_not_true__should_parse() {
  assert_expression!(
    PostgresDialect,
    "cond IS NOT TRUE",
    r#"(IsExpression
  (Identifier "cond")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordTrue "TRUE")))"#
  );
}

/// IS UNKNOWN boolean predicate
#[test]
fn postgres__expr__is_unknown__should_parse() {
  assert_expression!(
    PostgresDialect,
    "cond IS UNKNOWN",
    r#"(IsExpression
  (Identifier "cond")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordUnknown "UNKNOWN"))"#
  );
}
