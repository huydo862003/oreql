use super::*;

#[test]
fn oracle__concat__dpipe__should_parse() {
  assert_expression!(
    OracleDialect,
    "'a' || 'b'",
    r#"(BinaryExpression
  (StringLiteral
    (String "'a'"))
  (Operator
    (Whitespace " ")
    (DPipe "||"))
  (StringLiteral
    (Whitespace " ")
    (String "'b'")))"#
  );
}
