use super::*;

#[test]
fn duckdb__expr__parameter__positional__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "$1",
    r#"(PlaceholderExpression
  (Variable "$1"))"#
  );
}

#[test]
fn duckdb__expr__parameter__named__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "$param_name",
    r#"(PlaceholderExpression
  (Variable "$param_name"))"#
  );
}

#[test]
fn duckdb__expr__parameter__question_mark__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "?",
    r#"(PlaceholderExpression
  (Question "?"))"#
  );
}
