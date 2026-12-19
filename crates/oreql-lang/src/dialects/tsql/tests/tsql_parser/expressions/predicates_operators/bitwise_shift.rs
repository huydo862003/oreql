use super::*;

#[test]
fn tsql__expressions__bitwise_left_shift__should_parse() {
  assert_expression!(
    TsqlDialect,
    "a << 2",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (DLt "<<"))
  (NumberLiteral
    (Whitespace " ")
    (Number "2")))"#
  );
}

#[test]
fn tsql__expressions__bitwise_right_shift__should_parse() {
  assert_expression!(
    TsqlDialect,
    "a >> 2",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (DGt ">>"))
  (NumberLiteral
    (Whitespace " ")
    (Number "2")))"#
  );
}
