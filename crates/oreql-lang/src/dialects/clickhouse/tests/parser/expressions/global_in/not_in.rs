use super::*;

/// ClickHouse `GLOBAL NOT IN` broadcasts the subquery to all shards for exclusion
#[test]
fn clickhouse__expr__global_not_in__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "col GLOBAL NOT IN (1, 2)",
    r#"(InExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordGlobal "GLOBAL")
  (Whitespace " ")
  (KeywordNot "NOT")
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
