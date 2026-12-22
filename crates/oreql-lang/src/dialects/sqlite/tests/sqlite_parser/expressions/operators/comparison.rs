use super::*;

/* equality */

/// Equality operator
#[test]
fn sqlite__comparison__with_equality__should_parse() {
  assert_expression!(
    SqliteDialect,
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

/* not equal */

/// Not equal operator using !=
#[test]
fn sqlite__comparison__with_not_equal__should_parse() {
  assert_expression!(
    SqliteDialect,
    "x != y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Neq "!="))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

/* not equal alt */

/// Not equal operator using <>
#[test]
fn sqlite__comparison__with_not_equal_alt__should_parse() {
  assert_expression!(
    SqliteDialect,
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

/* logical and */

/// Logical AND operator
#[test]
fn sqlite__comparison__with_logical_and__should_parse() {
  assert_expression!(
    SqliteDialect,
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

/* logical or */

/// Logical OR operator
#[test]
fn sqlite__comparison__with_logical_or__should_parse() {
  assert_expression!(
    SqliteDialect,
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

/* less than */

/// Less than operator
#[test]
fn sqlite__comparison__with_less_than__should_parse() {
  assert_expression!(
    SqliteDialect,
    "x < y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Lt "<"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

/* greater than */

/// Greater than operator
#[test]
fn sqlite__comparison__with_greater_than__should_parse() {
  assert_expression!(
    SqliteDialect,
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

/* less or equal */

/// Less than or equal operator
#[test]
fn sqlite__comparison__with_less_or_equal__should_parse() {
  assert_expression!(
    SqliteDialect,
    "x <= y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Lte "<="))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

/* greater or equal */

/// Greater than or equal operator
#[test]
fn sqlite__comparison__with_greater_or_equal__should_parse() {
  assert_expression!(
    SqliteDialect,
    "x >= y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Gte ">="))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}
