use super::*;

/// ClickHouse `uniq(col)` approximate count distinct function
#[test]
fn clickhouse__expr__uniq__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "uniq(col)",
    r#"(CallExpression
  (Identifier "uniq")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}
