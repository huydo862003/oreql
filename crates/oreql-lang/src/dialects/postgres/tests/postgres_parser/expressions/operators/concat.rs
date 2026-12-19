use super::*;

/// String concatenation operator ||
#[test]
fn postgres__concat__two_strings__should_parse() {
  assert_expression!(
    PostgresDialect,
    "a || b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (DPipe "||"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

/// Chained string concatenation
#[test]
fn postgres__concat__chained_strings__should_parse() {
  assert_expression!(
    PostgresDialect,
    "'hello' || ' ' || 'world'",
    r#"(BinaryExpression
  (BinaryExpression
    (StringLiteral
      (String "'hello'"))
    (Operator
      (Whitespace " ")
      (DPipe "||"))
    (StringLiteral
      (Whitespace " ")
      (String "' '")))
  (Operator
    (Whitespace " ")
    (DPipe "||"))
  (StringLiteral
    (Whitespace " ")
    (String "'world'")))"#
  );
}
