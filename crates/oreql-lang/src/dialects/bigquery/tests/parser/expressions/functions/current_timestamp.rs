use super::*;

/// BigQuery CURRENT_TIMESTAMP() zero-arg call
#[test]
fn bigquery__expr__functions__current_timestamp__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "CURRENT_TIMESTAMP()",
    r#"(CallExpression
  (CallExpression
    (KeywordCurrentTimestamp "CURRENT_TIMESTAMP"))
  (LParen "(")
  (RParen ")"))"#
  );
}
