use super::*;

/// ILIKE case-insensitive pattern match
#[test]
fn postgres__ilike__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "name ILIKE '%smith%'",
    r#"(IlikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordIlike "ILIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%smith%'")))"#
  );
}

/// NOT ILIKE negated case-insensitive pattern match
#[test]
fn postgres__ilike__negated__should_parse() {
  assert_expression!(
    PostgresDialect,
    "name NOT ILIKE '%smith%'",
    r#"(IlikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordIlike "ILIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%smith%'")))"#
  );
}
