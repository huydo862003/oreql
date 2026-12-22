use super::*;

/// Trino supports EXPLAIN to show query execution plan
#[test]
fn trino__commands__explain__should_parse() {
  assert_tree!(
    TrinoDialect,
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
