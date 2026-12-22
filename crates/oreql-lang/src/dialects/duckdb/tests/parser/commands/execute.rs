use super::*;

#[test]
fn duckdb__execute__prepared__three_args__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "EXECUTE my_plan(1, 2, 3)",
    r#"(ExecuteStatement
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (Identifier "my_plan")
  (LParen "(")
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
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__execute__prepared__no_args__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "EXECUTE my_plan",
    r#"(ExecuteStatement
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (Identifier "my_plan"))"#
  );
}

#[test]
fn duckdb__execute__prepared__with_args__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "EXECUTE my_plan(1, 'value')",
    r#"(ExecuteStatement
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (Identifier "my_plan")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'value'"))
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__execute__string_arg__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "EXECUTE my_stmt('value')",
    r#"(ExecuteStatement
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (Identifier "my_stmt")
  (LParen "(")
  (StringLiteral
    (String "'value'"))
  (RParen ")"))"#
  );
}
