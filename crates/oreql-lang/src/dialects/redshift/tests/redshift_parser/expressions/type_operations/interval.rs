use super::*;

#[test]
fn redshift__interval_literal__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "INTERVAL '7' DAY",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (StringLiteral
    (Whitespace " ")
    (String "'7'"))
  (Whitespace " ")
  (Identifier "DAY"))"#
  );
}

#[test]
fn redshift__interval_month__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "INTERVAL '1' MONTH",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (StringLiteral
    (Whitespace " ")
    (String "'1'"))
  (Whitespace " ")
  (Identifier "MONTH"))"#
  );
}
