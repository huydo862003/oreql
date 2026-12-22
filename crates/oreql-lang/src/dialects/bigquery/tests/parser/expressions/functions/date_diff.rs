use super::*;

/// BigQuery DATE_DIFF to get difference between two dates
#[test]
fn bigquery__expr__functions__date_diff__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "DATE_DIFF(d1, d2, DAY)",
    r#"(CallExpression
  (Identifier "DATE_DIFF")
  (LParen "(")
  (Identifier "d1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "d2")
  (Comma ",")
  (Whitespace " ")
  (Identifier "DAY")
  (RParen ")"))"#
  );
}
