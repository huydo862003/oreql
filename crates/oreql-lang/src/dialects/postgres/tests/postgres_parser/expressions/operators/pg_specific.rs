use super::*;

#[test]
fn postgres__expression__posix_match__should_parse() {
  assert_expression!(
    PostgresDialect,
    "s ~ 'pattern'",
    r#"(BinaryExpression
  (Identifier "s")
  (Operator
    (Whitespace " ")
    (Tilde "~"))
  (StringLiteral
    (Whitespace " ")
    (String "'pattern'")))"#
  );
}

#[test]
fn postgres__expression__posix_match_case_insensitive__should_parse() {
  assert_expression!(
    PostgresDialect,
    "s ~* 'pattern'",
    r#"(BinaryExpression
  (Identifier "s")
  (Operator
    (Whitespace " ")
    (TildeStar "~*"))
  (StringLiteral
    (Whitespace " ")
    (String "'pattern'")))"#
  );
}

#[test]
fn postgres__expression__array_contains__should_parse() {
  assert_expression!(
    PostgresDialect,
    "ARRAY[1,2,3] @> ARRAY[1]",
    r#"(BinaryExpression
  (ArrayExpression
    (KeywordArray "ARRAY")
    (LBracket "[")
    (NumberLiteral
      (Number "1"))
    (Comma ",")
    (NumberLiteral
      (Number "2"))
    (Comma ",")
    (NumberLiteral
      (Number "3"))
    (RBracket "]"))
  (Operator
    (Whitespace " ")
    (AtGt "@>"))
  (ArrayExpression
    (Whitespace " ")
    (KeywordArray "ARRAY")
    (LBracket "[")
    (NumberLiteral
      (Number "1"))
    (RBracket "]")))"#
  );
}
