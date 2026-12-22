use super::*;

/// DuckDB ~ regex match operator
#[test]
fn duckdb__expr__regex__tilde__should_parse() {
  assert_expression!(
    DuckdbDialect,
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
