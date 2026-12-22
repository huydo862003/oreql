use super::*;

/// RETURN - ISO SQL routine return with no value
#[test]
fn base__return__no_value__should_parse() {
  assert_tree!(
    "RETURN",
    r#"(ReturnStatement
  (KeywordReturn "RETURN"))"#
  );
}

/// RETURN expr - ISO SQL routine return with expression
#[test]
fn base__return__with_value__should_parse() {
  assert_tree!(
    "RETURN 42",
    r#"(ReturnStatement
  (KeywordReturn "RETURN")
  (NumberLiteral
    (Whitespace " ")
    (Number "42")))"#
  );
}

#[test]
fn base__return__expression__should_parse() {
  assert_tree!(
    "RETURN a + b",
    r#"(ReturnStatement
  (KeywordReturn "RETURN")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "a")
    (Operator
      (Whitespace " ")
      (Plus "+"))
    (Whitespace " ")
    (Identifier "b")))"#
  );
}
