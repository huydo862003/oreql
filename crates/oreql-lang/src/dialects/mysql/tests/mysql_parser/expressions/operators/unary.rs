use super::*;

/// Unary NOT expression
#[test]
fn mysql__unary__with_not_expression__should_parse() {
  assert_expression!(
    MysqlDialect,
    "NOT x",
    r#"(UnaryExpression
  (Operator
    (KeywordNot "NOT"))
  (Whitespace " ")
  (Identifier "x"))"#
  );
}

/// Unary minus expression
#[test]
fn mysql__unary__with_minus_expression__should_parse() {
  assert_expression!(
    MysqlDialect,
    "-x",
    r#"(UnaryExpression
  (Operator
    (Minus "-"))
  (Identifier "x"))"#
  );
}

/// Unary bitwise NOT expression
#[test]
fn mysql__unary__with_bitwise_not_expression__should_parse() {
  assert_expression!(
    MysqlDialect,
    "~x",
    r#"(UnaryExpression
  (Operator
    (Tilde "~"))
  (Identifier "x"))"#
  );
}

/// Unary plus expression
#[test]
fn mysql__unary__with_plus_expression__should_parse() {
  assert_expression!(
    MysqlDialect,
    "+x",
    r#"(UnaryExpression
  (Operator
    (Plus "+"))
  (Identifier "x"))"#
  );
}
