use super::*;

/// Redshift INTERVAL with YEAR TO MONTH qualifier
#[test]
fn redshift__expr__interval_year_to_month__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "INTERVAL '1-2' YEAR TO MONTH",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (StringLiteral
    (Whitespace " ")
    (String "'1-2'"))
  (Whitespace " ")
  (Identifier "YEAR")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "MONTH"))"#
  );
}

/// Redshift INTERVAL with DAY TO SECOND qualifier
#[test]
fn redshift__expr__interval_day_to_second__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "INTERVAL '1 2:03:04' DAY TO SECOND",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (StringLiteral
    (Whitespace " ")
    (String "'1 2:03:04'"))
  (Whitespace " ")
  (Identifier "DAY")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "SECOND"))"#
  );
}
