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
