use super::*;

/// Boolean AND
#[test]
fn postgres__boolean__and__should_parse() {
  assert_expression!(
    PostgresDialect,
    "a AND b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (KeywordAnd "AND"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

/// Boolean OR
#[test]
fn postgres__boolean__or__should_parse() {
  assert_expression!(
    PostgresDialect,
    "a OR b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (KeywordOr "OR"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

/// TRUE literal
#[test]
fn postgres__boolean__true_literal__should_parse() {
  assert_expression!(
    PostgresDialect,
    "TRUE",
    r#"(BooleanLiteral
  (KeywordTrue "TRUE"))"#
  );
}

/// FALSE literal
#[test]
fn postgres__boolean__false_literal__should_parse() {
  assert_expression!(
    PostgresDialect,
    "FALSE",
    r#"(BooleanLiteral
  (KeywordFalse "FALSE"))"#
  );
}
