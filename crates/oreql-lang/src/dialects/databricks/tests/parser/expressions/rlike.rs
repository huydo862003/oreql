use super::*;

/// Databricks RLIKE regex match operator (alias for REGEXP)
#[test]
fn databricks__expressions__rlike__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "name RLIKE '[a-z]+'",
    r#"(RlikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordRlike "RLIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'[a-z]+'")))"#
  );
}
