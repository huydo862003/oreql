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
