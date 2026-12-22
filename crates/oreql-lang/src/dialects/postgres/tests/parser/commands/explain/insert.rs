use super::*;

/// EXPLAIN with an INSERT statement
#[test]
fn postgres__explain__insert__should_parse() {
  assert_tree!(
    PostgresDialect,
    "EXPLAIN INSERT INTO t VALUES (1)",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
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

#[test]
fn postgres__explain__insert_values__should_parse() {
  assert_tree!(
    PostgresDialect,
    "EXPLAIN INSERT INTO t (a, b) VALUES (1, 2)",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (InsertStatement
    (Whitespace " ")
    (KeywordInsert "INSERT")
    (IntoClause
      (Whitespace " ")
      (KeywordInto "INTO")
      (Whitespace " ")
      (Identifier "t")
      (Whitespace " ")
      (LParen "(")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")
      (RParen ")"))
    (ValuesClause
      (Whitespace " ")
      (KeywordValues "VALUES")
      (TupleExpression
        (Whitespace " ")
        (LParen "(")
        (NumberLiteral
          (Number "1"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))
        (RParen ")")))))"#
  );
}

#[test]
fn postgres__explain__insert_select__should_parse() {
  assert_tree!(
    PostgresDialect,
    "EXPLAIN INSERT INTO t SELECT * FROM s",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (InsertStatement
    (Whitespace " ")
    (KeywordInsert "INSERT")
    (IntoClause
      (Whitespace " ")
      (KeywordInto "INTO")
      (Whitespace " ")
      (Identifier "t"))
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
          (Identifier "s"))))))"#
  );
}
