use super::*;

#[test]
fn oracle__comparison__equality__should_parse() {
  assert_expression!(
    OracleDialect,
    "a = 1",
    r#"(BinaryExpression
  (KeywordA "a")
  (Operator
    (Whitespace " ")
    (Eq "="))
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}
