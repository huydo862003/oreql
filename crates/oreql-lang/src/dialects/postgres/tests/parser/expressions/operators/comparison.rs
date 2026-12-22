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
    (LtGt "<>"))
  (Whitespace " ")
  (Identifier "y"))"#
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
