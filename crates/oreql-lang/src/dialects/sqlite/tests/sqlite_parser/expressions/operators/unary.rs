use super::*;

/// Unary NOT expression
#[test]
fn sqlite__not_expression__basic__should_parse() {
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
fn sqlite__unary_minus_expression__basic__should_parse() {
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
fn sqlite__bitwise_not_expression__basic__should_parse() {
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
fn sqlite__unary_plus_expression__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "+x",
    r#"(UnaryExpression
  (Operator
    (Plus "+"))
  (Identifier "x"))"#
  );
}

#[test]
fn sqlite__unary_plus__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "+x",
    r#"(UnaryExpression
  (Operator
    (Plus "+"))
  (Identifier "x"))"#
  );
}

#[test]
fn sqlite__or_and_precedence__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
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
