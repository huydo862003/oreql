use super::*;

#[test]
fn postgres__explain__analyze_select__should_parse() {
  assert_tree!(
    PostgresDialect,
    "EXPLAIN ANALYZE SELECT * FROM t WHERE a = 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordAnalyze "ANALYZE")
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
        (Identifier "t")))
    (WhereClause
      (Whitespace " ")
      (KeywordWhere "WHERE")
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

#[test]
fn postgres__explain__analyze_update__should_parse() {
  assert_tree!(
    PostgresDialect,
    "EXPLAIN ANALYZE UPDATE t SET a = 1 WHERE id = 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordAnalyze "ANALYZE")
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
          (Number "1"))))
    (WhereClause
      (Whitespace " ")
      (KeywordWhere "WHERE")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "id")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}
