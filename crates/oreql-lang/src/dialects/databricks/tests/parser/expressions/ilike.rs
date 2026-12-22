use super::*;

/// Databricks ILIKE case-insensitive pattern match
#[test]
fn databricks__expressions__ilike__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "name ILIKE '%smith%'",
    r#"(IlikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordIlike "ILIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%smith%'")))"#
  );
}
