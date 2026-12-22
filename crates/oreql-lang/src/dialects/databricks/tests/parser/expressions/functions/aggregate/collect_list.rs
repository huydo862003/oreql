use super::*;

/// Databricks `COLLECT_LIST(col)` aggregate function
#[test]
fn databricks__expr__collect_list__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "COLLECT_LIST(col)",
    r#"(CallExpression
  (Identifier "COLLECT_LIST")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}
