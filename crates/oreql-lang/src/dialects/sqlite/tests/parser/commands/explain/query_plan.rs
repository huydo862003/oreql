use super::*;

/* EXPLAIN QUERY PLAN */

/// EXPLAIN QUERY PLAN wrapping a SELECT statement
#[test]
fn sqlite__explain__query_plan_select__should_parse() {
  assert_tree!(
    SqliteDialect,
    "EXPLAIN QUERY PLAN SELECT 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordQuery "QUERY")
  (Whitespace " ")
  (KeywordPlan "PLAN")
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

/// EXPLAIN QUERY PLAN wrapping a SELECT with FROM clause
#[test]
fn sqlite__explain__query_plan_select_from__should_parse() {
  assert_tree!(
    SqliteDialect,
    "EXPLAIN QUERY PLAN SELECT * FROM t",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordQuery "QUERY")
  (Whitespace " ")
  (KeywordPlan "PLAN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (StarExpression
          (Whitespace " ")
          (Star "*"))))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// EXPLAIN QUERY PLAN wrapping an INSERT statement
#[test]
fn sqlite__explain__query_plan_insert__should_parse() {
  assert_tree!(
    SqliteDialect,
    "EXPLAIN QUERY PLAN INSERT INTO t VALUES (1)",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordQuery "QUERY")
  (Whitespace " ")
  (KeywordPlan "PLAN")
  (InsertStatement
    (Whitespace " ")
    (KeywordInsert "INSERT")
    (IntoClause
      (Whitespace " ")
      (KeywordInto "INTO")
      (Whitespace " ")
      (Identifier "t"))
    (ValuesClause
      (Whitespace " ")
      (KeywordValues "VALUES")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (NumberLiteral
          (Number "1"))
        (RParen ")")))))"#
  );
}

/// EXPLAIN QUERY PLAN wrapping an UPDATE statement
#[test]
fn sqlite__explain__query_plan_update__should_parse() {
  assert_tree!(
    SqliteDialect,
    "EXPLAIN QUERY PLAN UPDATE t SET a = 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordQuery "QUERY")
  (Whitespace " ")
  (KeywordPlan "PLAN")
  (UpdateStatement
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))
    (SetClause
      (Whitespace " ")
      (KeywordSet "SET")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "a")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

/// EXPLAIN QUERY PLAN wrapping a DELETE statement
#[test]
fn sqlite__explain__query_plan_delete__should_parse() {
  assert_tree!(
    SqliteDialect,
    "EXPLAIN QUERY PLAN DELETE FROM t",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordQuery "QUERY")
  (Whitespace " ")
  (KeywordPlan "PLAN")
  (DeleteStatement
    (Whitespace " ")
    (KeywordDelete "DELETE")
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}
