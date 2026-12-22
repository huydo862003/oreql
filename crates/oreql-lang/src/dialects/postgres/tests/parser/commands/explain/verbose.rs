use super::*;

#[test]
fn postgres__explain__verbose_select__should_parse() {
  assert_tree!(
    PostgresDialect,
    "EXPLAIN VERBOSE SELECT * FROM t",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordVerbose "VERBOSE")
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

#[test]
fn postgres__explain__verbose_update__should_parse() {
  assert_tree!(
    PostgresDialect,
    "EXPLAIN VERBOSE UPDATE t SET a = 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordVerbose "VERBOSE")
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
