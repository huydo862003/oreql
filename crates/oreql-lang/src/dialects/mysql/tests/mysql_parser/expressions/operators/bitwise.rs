use super::*;

/// Bitwise AND
#[test]
fn mysql__bitwise__and__should_parse() {
  assert_expression!(
    MysqlDialect,
    "a & b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Amp "&"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

/// Bitwise OR
#[test]
fn mysql__bitwise__or__should_parse() {
  assert_expression!(
    MysqlDialect,
    "a | b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Pipe "|"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

/// Bitwise XOR
#[test]
fn mysql__bitwise__xor__should_parse() {
  assert_expression!(
    MysqlDialect,
    "a ^ b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Caret "^"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

/// Bitwise shift left
#[test]
fn mysql__bitwise__shift_left__should_parse() {
  assert_expression!(
    MysqlDialect,
    "a << 1",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (DLt "<<"))
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}

/// Bitwise shift right
#[test]
fn mysql__bitwise__shift_right__should_parse() {
  assert_expression!(
    MysqlDialect,
    "a >> 1",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (DGt ">>"))
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}
