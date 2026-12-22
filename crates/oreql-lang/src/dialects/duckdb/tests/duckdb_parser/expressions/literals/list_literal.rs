use super::*;

#[test]
fn duckdb__expr__list__empty__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "[]",
    r#"(ArrayExpression
  (LBracket "[")
  (RBracket "]"))"#
  );
}

#[test]
fn duckdb__expr__list__integers__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "[1, 2, 3]",
    r#"(ArrayExpression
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

#[test]
fn duckdb__expr__list__strings__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "['a', 'b', 'c']",
    r#"(ArrayExpression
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

#[test]
fn duckdb__expr__list__nested__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "[[1, 2], [3, 4]]",
    r#"(ArrayExpression
  (LBracket "[")
  (ArrayExpression
    (LBracket "[")
    (NumberLiteral
      (Number "1"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "2"))
    (RBracket "]"))
  (Comma ",")
  (ArrayExpression
    (Whitespace " ")
    (LBracket "[")
    (NumberLiteral
      (Number "3"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "4"))
    (RBracket "]"))
  (RBracket "]"))"#
  );
}
