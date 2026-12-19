use super::*;

/* bitwise AND */

/// Bitwise AND operator
#[test]
fn sqlite__bitwise__with_bitwise_and__should_parse() {
  assert_expression!(
    SqliteDialect,
    "x & y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Amp "&"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

/* bitwise OR */

/// Bitwise OR operator
#[test]
fn sqlite__bitwise__with_bitwise_or__should_parse() {
  assert_expression!(
    SqliteDialect,
    "x | y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Pipe "|"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}
