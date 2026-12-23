use super::*;

#[test]
fn hive__bitwise_and__basic__should_parse() {
  assert_expression!(
    HiveDialect,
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
fn hive__bitwise_or__basic__should_parse() {
  assert_expression!(
    HiveDialect,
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
fn hive__bitwise_xor__basic__should_parse() {
  assert_expression!(
    HiveDialect,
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
fn hive__bitwise_not__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "~x",
    r#"(UnaryExpression
  (Operator
    (Tilde "~"))
  (Identifier "x"))"#
  );
}
