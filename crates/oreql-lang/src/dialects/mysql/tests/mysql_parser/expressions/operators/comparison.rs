use super::*;

/// Equality comparison
#[test]
fn mysql__comparison__equality__should_parse() {
  assert_expression!(
    MysqlDialect,
    "a = b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Eq "="))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

/// Logical AND
#[test]
fn mysql__comparison__logical_and__should_parse() {
  assert_expression!(
    MysqlDialect,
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

/// Logical OR
#[test]
fn mysql__comparison__logical_or__should_parse() {
  assert_expression!(
    MysqlDialect,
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

/// Less-than comparison
#[test]
fn mysql__comparison__less_than__should_parse() {
  assert_expression!(
    MysqlDialect,
    "a < b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Lt "<"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}
