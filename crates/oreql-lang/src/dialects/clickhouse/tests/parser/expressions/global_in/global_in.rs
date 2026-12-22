use super::*;

/// ClickHouse `GLOBAL IN` broadcasts the subquery to all shards (distributed query optimization)
#[test]
fn clickhouse__expr__global_in__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "col GLOBAL IN (1, 2)",
    r#"(InExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordGlobal "GLOBAL")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}
