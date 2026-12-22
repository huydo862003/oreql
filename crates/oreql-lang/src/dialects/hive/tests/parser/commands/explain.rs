use super::*;

/// Hive supports EXPLAIN to show query execution plan
#[test]
fn hive__commands__explain__should_parse() {
  assert_tree!(
    HiveDialect,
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
