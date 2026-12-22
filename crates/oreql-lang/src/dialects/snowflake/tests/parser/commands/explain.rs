use super::*;

/// Snowflake supports EXPLAIN to show query execution plan
#[test]
fn snowflake__commands__explain__should_parse() {
  assert_tree!(
    SnowflakeDialect,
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
