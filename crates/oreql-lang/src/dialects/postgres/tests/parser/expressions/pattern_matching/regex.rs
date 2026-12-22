use super::*;

/// Case-sensitive regex match operator ~
#[test]
fn postgres__regex__match__should_parse() {
  assert_expression!(
    PostgresDialect,
    "name ~ '^foo'",
    r#"(BinaryExpression
  (Identifier "name")
  (Operator
    (Whitespace " ")
    (Tilde "~"))
  (StringLiteral
    (Whitespace " ")
    (String "'^foo'")))"#
  );
}

/// Case-insensitive regex match operator ~*
#[test]
fn postgres__regex__case_insensitive_match__should_parse() {
  assert_expression!(
    PostgresDialect,
    "name ~* '^foo'",
    r#"(BinaryExpression
  (Identifier "name")
  (Operator
    (Whitespace " ")
    (TildeStar "~*"))
  (StringLiteral
    (Whitespace " ")
    (String "'^foo'")))"#
  );
}

/// Negated case-sensitive regex match operator !~
#[test]
fn postgres__regex__not_match__should_parse() {
  assert_expression!(
    PostgresDialect,
    "name !~ '^foo'",
    r#"(BinaryExpression
  (Identifier "name")
  (Operator
    (Whitespace " ")
    (ExclamationTilde "!~"))
  (StringLiteral
    (Whitespace " ")
    (String "'^foo'")))"#
  );
}

/// Negated case-insensitive regex match operator !~*
#[test]
fn postgres__regex__not_case_insensitive_match__should_parse() {
  assert_expression!(
    PostgresDialect,
    "name !~* '^foo'",
    r#"(BinaryExpression
  (Identifier "name")
  (Operator
    (Whitespace " ")
    (ExclamationTildeStar "!~*"))
  (StringLiteral
    (Whitespace " ")
    (String "'^foo'")))"#
  );
}
