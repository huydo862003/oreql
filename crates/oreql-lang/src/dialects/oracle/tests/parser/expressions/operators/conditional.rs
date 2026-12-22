use super::*;

#[test]
fn oracle__operators__nvl2__should_parse() {
  assert_expression!(
    OracleDialect,
    "NVL2(salary, salary * 1.1, 0)",
    r#"(CallExpression
  (Identifier "NVL2")
  (LParen "(")
  (Identifier "salary")
  (Comma ",")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "salary")
    (Operator
      (Whitespace " ")
      (Star "*"))
    (NumberLiteral
      (Whitespace " ")
      (Number "1.1")))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}
