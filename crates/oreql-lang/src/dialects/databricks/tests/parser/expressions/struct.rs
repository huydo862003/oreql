use super::*;

/// Databricks STRUCT(expr1, expr2): struct constructor
#[test]
fn databricks__expr__struct__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "STRUCT(1, 'alice')",
    r#"(StructExpression
  (KeywordStruct "STRUCT")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'alice'"))
  (RParen ")"))"#
  );
}
