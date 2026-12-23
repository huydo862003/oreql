use super::*;

/// Unary negation prefix operator
#[test]
fn postgres__unary__negation__should_parse() {
  assert_expression!(
    PostgresDialect,
    "-x",
    r#"(UnaryExpression
  (Operator
    (Minus "-"))
  (Identifier "x"))"#
  );
}

/// NOT prefix operator
#[test]
fn postgres__unary__not_prefix__should_parse() {
  assert_expression!(
    PostgresDialect,
    "NOT a AND b",
    r#"(BinaryExpression
  (UnaryExpression
    (Operator
      (KeywordNot "NOT"))
    (Whitespace " ")
    (Identifier "a"))
  (Operator
    (Whitespace " ")
    (KeywordAnd "AND"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn postgres__unary_plus__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "+x",
    r#"(UnaryExpression
  (Operator
    (Plus "+"))
  (Identifier "x"))"#
  );
}

#[test]
fn postgres__or_and_precedence__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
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
