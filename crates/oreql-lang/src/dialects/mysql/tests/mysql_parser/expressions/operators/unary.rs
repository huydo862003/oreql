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

#[test]
fn mysql__unary_plus__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "+x",
    r#"(UnaryExpression
  (Operator
    (Plus "+"))
  (Identifier "x"))"#
  );
}

#[test]
fn mysql__or_and_precedence__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "a OR b AND c",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (KeywordOr "OR"))
  (BinaryExpression
    (Whitespace " ")
    (Identifier "b")
    (Operator
      (Whitespace " ")
      (KeywordAnd "AND"))
    (Whitespace " ")
    (Identifier "c")))"#
  );
}
