use super::*;

/// ClickHouse `toDate(str)` date conversion function
#[test]
fn clickhouse__expr__to_date__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "toDate('2024-01-01')",
    r#"(CallExpression
  (Identifier "toDate")
  (LParen "(")
  (StringLiteral
    (String "'2024-01-01'"))
  (RParen ")"))"#
  );
}
