use super::*;

/// RETURN - ISO SQL routine return with no value
#[test]
fn postgres__return__no_value__should_parse() {
  assert_tree!(
    PostgresDialect,
    "RETURN",
    r#"(ErrorNode
  (Identifier "RETURN"))"#
  );
}

/// RETURN expr - ISO SQL routine return with expression
#[test]
fn postgres__return__with_value__should_parse() {
  assert_tree!(
    PostgresDialect,
    "RETURN 42",
    r#"(ErrorNode
  (Identifier "RETURN")
  (Whitespace " ")
  (Number "42"))"#
  );
}

#[test]
fn postgres__return__expression__should_parse() {
  assert_tree!(
    PostgresDialect,
    "RETURN a + b",
    r#"(ErrorNode
  (Identifier "RETURN")
  (Whitespace " ")
  (Identifier "a")
  (Whitespace " ")
  (Plus "+")
  (Whitespace " ")
  (Identifier "b"))"#
  );
}
