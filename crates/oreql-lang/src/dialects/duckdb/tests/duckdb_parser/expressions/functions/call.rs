use super::*;

#[test]
fn duckdb__expr__function__basic__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "count(*)",
    r#"(CallExpression
  (Identifier "count")
  (LParen "(")
  (StarExpression
    (Star "*"))
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__expr__function__with_args__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "concat(a, b, c)",
    r#"(CallExpression
  (Identifier "concat")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__expr__function__named_arg__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "func(x := 1)",
    r#"(CallExpression
  (Identifier "func")
  (LParen "(")
  (BinaryExpression
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (ColonEq ":="))
    (NumberLiteral
      (Whitespace " ")
      (Number "1")))
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__expr__function__coalesce__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "COALESCE(a, b, c)",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__expr__function__nullif__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "NULLIF(a, 0)",
    r#"(CallExpression
  (Identifier "NULLIF")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}
