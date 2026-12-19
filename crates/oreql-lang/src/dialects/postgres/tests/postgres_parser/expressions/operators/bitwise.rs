use super::*;

/// Bitwise AND - token is Amp
#[test]
fn postgres__bitwise__and__should_parse() {
  assert_expression!(
    PostgresDialect,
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

/// Bitwise OR - token is Pipe
#[test]
fn postgres__bitwise__or__should_parse() {
  assert_expression!(
    PostgresDialect,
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

/// Left shift operator <<
#[test]
fn postgres__bitwise__left_shift__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x << 2",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (DLt "<<"))
  (NumberLiteral
    (Whitespace " ")
    (Number "2")))"#
  );
}

/// Right shift operator >>
#[test]
fn postgres__bitwise__right_shift__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x >> 2",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (DGt ">>"))
  (NumberLiteral
    (Whitespace " ")
    (Number "2")))"#
  );
}
