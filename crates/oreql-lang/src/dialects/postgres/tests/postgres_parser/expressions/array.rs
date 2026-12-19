use super::*;

/// ARRAY constructor with integer elements
#[test]
fn postgres__array__integer_literal__should_parse() {
  assert_expression!(
    PostgresDialect,
    "ARRAY[1, 2, 3]",
    r#"(ArrayExpression
  (KeywordArray "ARRAY")
  (LBracket "[")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RBracket "]"))"#
  );
}

/// ARRAY constructor with string elements
#[test]
fn postgres__array__string_literals__should_parse() {
  assert_expression!(
    PostgresDialect,
    "ARRAY['a', 'b', 'c']",
    r#"(ArrayExpression
  (KeywordArray "ARRAY")
  (LBracket "[")
  (StringLiteral
    (String "'a'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'b'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'c'"))
  (RBracket "]"))"#
  );
}
