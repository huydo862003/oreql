use super::*;

/// `x ~ 'pattern'` regex match
#[test]
fn postgres__expr__regex_tilde__should_parse() {
  assert_expression!(
    PostgresDialect,
    "name ~ '^[A-Z]'",
    r#"(BinaryExpression
  (Identifier "name")
  (Operator
    (Whitespace " ")
    (Tilde "~"))
  (StringLiteral
    (Whitespace " ")
    (String "'^[A-Z]'")))"#
  );
}

/// `x ~* 'pattern'` case-insensitive regex match
#[test]
fn postgres__expr__regex_tilde_star__should_parse() {
  assert_expression!(
    PostgresDialect,
    "name ~* '^[a-z]'",
    r#"(BinaryExpression
  (Identifier "name")
  (Operator
    (Whitespace " ")
    (TildeStar "~*"))
  (StringLiteral
    (Whitespace " ")
    (String "'^[a-z]'")))"#
  );
}

/// `x !~ 'pattern'` regex not match
#[test]
fn postgres__expr__regex_not_tilde__should_parse() {
  assert_expression!(
    PostgresDialect,
    "name !~ '^[0-9]'",
    r#"(BinaryExpression
  (Identifier "name")
  (Operator
    (Whitespace " ")
    (ExclamationTilde "!~"))
  (StringLiteral
    (Whitespace " ")
    (String "'^[0-9]'")))"#
  );
}

/// `x !~* 'pattern'` case-insensitive regex not match
#[test]
fn postgres__expr__regex_not_tilde_star__should_parse() {
  assert_expression!(
    PostgresDialect,
    "name !~* '^[0-9]'",
    r#"(BinaryExpression
  (Identifier "name")
  (Operator
    (Whitespace " ")
    (ExclamationTildeStar "!~*"))
  (StringLiteral
    (Whitespace " ")
    (String "'^[0-9]'")))"#
  );
}
