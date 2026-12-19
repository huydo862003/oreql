use super::*;

/// Unary NOT expression
#[test]
fn sqlite__not_expression() {
  assert_expression!(
    SqliteDialect,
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
fn sqlite__unary_minus_expression() {
  assert_expression!(
    SqliteDialect,
    "-x",
    r#"(UnaryExpression
  (Operator
    (Minus "-"))
  (Identifier "x"))"#
  );
}

/// Unary bitwise NOT expression
#[test]
fn sqlite__bitwise_not_expression() {
  assert_expression!(
    SqliteDialect,
    "~x",
    r#"(UnaryExpression
  (Operator
    (Tilde "~"))
  (Identifier "x"))"#
  );
}

/// Unary plus expression
#[test]
fn sqlite__unary_plus_expression() {
  assert_expression!(
    SqliteDialect,
    "+x",
    r#"(UnaryExpression
  (Operator
    (Plus "+"))
  (Identifier "x"))"#
  );
}
