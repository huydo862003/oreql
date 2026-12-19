use super::*;

#[test]
fn oracle__arithmetic__addition__should_parse() {
  assert_expression!(
    OracleDialect,
    "1 + 2",
    r#"(BinaryExpression
  (NumberLiteral
    (Number "1"))
  (Operator
    (Whitespace " ")
    (Plus "+"))
  (NumberLiteral
    (Whitespace " ")
    (Number "2")))"#
  );
}
