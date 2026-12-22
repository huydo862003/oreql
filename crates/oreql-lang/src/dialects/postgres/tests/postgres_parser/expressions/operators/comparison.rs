use super::*;

/// Equality operator
#[test]
fn postgres__comparison__equality__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x = y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Eq "="))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

/// Not equal operator
#[test]
fn postgres__comparison__not_equal__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x <> y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Neq "<>"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

/// Logical AND operator
#[test]
fn postgres__comparison__logical_and__should_parse() {
  assert_expression!(
    PostgresDialect,
    "a AND b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (KeywordAnd "AND"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

/// Logical OR operator
#[test]
fn postgres__comparison__logical_or__should_parse() {
  assert_expression!(
    PostgresDialect,
    "a OR b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (KeywordOr "OR"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

/// Greater than operator
#[test]
fn postgres__comparison__greater_than__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x > y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Gt ">"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}
