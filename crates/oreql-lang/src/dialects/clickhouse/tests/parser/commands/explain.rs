use super::*;

/// ClickHouse supports EXPLAIN to show query execution plan
#[test]
fn clickhouse__commands__explain__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "EXPLAIN SELECT 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}
