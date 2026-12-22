use super::*;

/// Databricks COUNT(DISTINCT col): distinct aggregate
#[test]
fn databricks__expr__functions__count_distinct__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "COUNT(DISTINCT col)",
    r#"(CallExpression
  (Identifier "COUNT")
  (LParen "(")
  (SetQuantifier
    (KeywordDistinct "DISTINCT"))
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Databricks SUM(DISTINCT amount): distinct sum
#[test]
fn databricks__expr__functions__sum_distinct__should_parse() {
  assert_expression!(
    DatabricksDialect,
    "SUM(DISTINCT amount)",
    r#"(CallExpression
  (Identifier "SUM")
  (LParen "(")
  (SetQuantifier
    (KeywordDistinct "DISTINCT"))
  (Whitespace " ")
  (Identifier "amount")
  (RParen ")"))"#
  );
}
