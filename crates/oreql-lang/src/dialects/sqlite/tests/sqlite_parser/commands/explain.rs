use super::*;

/// EXPLAIN shows the execution plan for a statement
#[test]
fn explain_select() {
  assert_tree!(
    SqliteDialect,
    "EXPLAIN SELECT 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/* EXPLAIN QUERY PLAN */

/// EXPLAIN QUERY PLAN shows the query plan for a statement
#[test]
#[ignore]
fn explain_query_plan_select() {
  assert_tree!(
    SqliteDialect,
    "EXPLAIN QUERY PLAN SELECT 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (Identifier "QUERY")
  (Whitespace " ")
  (Identifier "PLAN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
