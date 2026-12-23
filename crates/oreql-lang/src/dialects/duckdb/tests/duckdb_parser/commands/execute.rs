use super::*;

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
