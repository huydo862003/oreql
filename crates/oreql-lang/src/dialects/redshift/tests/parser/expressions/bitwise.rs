use super::*;

#[test]
fn redshift__bitwise_and__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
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

#[test]
fn redshift__bitwise_or__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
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

#[test]
fn redshift__bitwise_xor__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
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

#[test]
fn redshift__bitwise_shift_left__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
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
fn redshift__bitwise_shift_right__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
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
