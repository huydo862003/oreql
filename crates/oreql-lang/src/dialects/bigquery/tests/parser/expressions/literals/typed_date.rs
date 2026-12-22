use super::*;

/// BigQuery DATE '...' typed date literal
#[test]
fn bigquery__literals__typed_date__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "DATE '2023-01-01'",
    r#"(DateLiteral
  (KeywordDate "DATE")
  (StringLiteral
    (Whitespace " ")
    (String "'2023-01-01'")))"#
  );
}
