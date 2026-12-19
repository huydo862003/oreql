use super::*;

/// Unary negation prefix operator
#[test]
fn postgres__unary__negation__should_parse() {
  assert_expression!(
    PostgresDialect,
    "-x",
    r#"(UnaryExpression
  (Operator
    (Minus "-"))
  (Identifier "x"))"#
  );
}

/// NOT prefix operator
#[test]
fn postgres__unary__not_prefix__should_parse() {
  assert_expression!(
    PostgresDialect,
    "NOT a AND b",
    r#"(BinaryExpression
  (UnaryExpression
    (Operator
      (KeywordNot "NOT"))
    (Whitespace " ")
    (Identifier "a"))
  (Operator
    (Whitespace " ")
    (KeywordAnd "AND"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}
