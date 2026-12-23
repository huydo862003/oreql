use super::*;

#[test]
fn tsql__bitwise_left_shift__basic__should_parse() {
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
fn tsql__bitwise_right_shift__basic__should_parse() {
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
