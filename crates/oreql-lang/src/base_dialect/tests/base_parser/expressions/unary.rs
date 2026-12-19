use super::*;

/// Unary prefix operator
#[test]
fn base__unary__unary_negation__should_parse() {
  assert_expression!(
    "-x",
    r#"(UnaryExpression
  (Operator
    (Minus "-"))
  (Identifier "x"))"#
  );
}

/// NOT prefix operator
#[test]
fn base__unary__not_prefix__should_parse() {
  assert_expression!(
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
