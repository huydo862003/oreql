use super::*;

#[test]
fn oracle__unary__negation__should_parse() {
  assert_expression!(
    OracleDialect,
    "-1",
    r#"(UnaryExpression
  (Operator
    (Minus "-"))
  (NumberLiteral
    (Number "1")))"#
  );
}

#[test]
fn oracle__unary__not__should_parse() {
  assert_expression!(
    OracleDialect,
    "NOT x",
    r#"(UnaryExpression
  (Operator
    (KeywordNot "NOT"))
  (Whitespace " ")
  (Identifier "x"))"#
  );
}
