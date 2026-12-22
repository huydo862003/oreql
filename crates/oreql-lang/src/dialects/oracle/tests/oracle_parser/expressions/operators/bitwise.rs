use super::*;

#[test]
fn oracle__bitwise__and__should_parse() {
  assert_expression!(
    OracleDialect,
    "a & b",
    r#"(BinaryExpression
  (KeywordA "a")
  (Operator
    (Whitespace " ")
    (Amp "&"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn oracle__bitwise__or__should_parse() {
  assert_expression!(
    OracleDialect,
    "a | b",
    r#"(BinaryExpression
  (KeywordA "a")
  (Operator
    (Whitespace " ")
    (Pipe "|"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn oracle__bitwise__xor__should_parse() {
  assert_expression!(
    OracleDialect,
    "a ^ b",
    r#"(BinaryExpression
  (KeywordA "a")
  (Operator
    (Whitespace " ")
    (Caret "^"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}
