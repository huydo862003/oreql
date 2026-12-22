use super::*;

/// Databricks `DATE_FORMAT(dt, 'yyyy-MM-dd')` date formatting function
#[test]
fn databricks__expr__date_format__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "DATE_FORMAT(dt, 'yyyy-MM-dd')",
    r#"(CallExpression
  (Identifier "DATE_FORMAT")
  (LParen "(")
  (Identifier "dt")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'yyyy-MM-dd'"))
  (RParen ")"))"#
  );
}
