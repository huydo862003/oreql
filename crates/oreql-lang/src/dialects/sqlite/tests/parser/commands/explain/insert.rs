use super::*;

/// EXPLAIN wrapping an INSERT statement
#[test]
fn sqlite__explain__insert__should_parse() {
  assert_tree!(
    SqliteDialect,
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
fn sqlite__explain__insert__select__should_parse() {
  assert_tree!(
    SqliteDialect,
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

#[test]
fn sqlite__explain__insert__multi_values__should_parse() {
  assert_tree!(
    SqliteDialect,
    "EXPLAIN INSERT INTO t VALUES (1, 2), (3, 4)",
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
      (TupleExpression
        (Whitespace " ")
        (LParen "(")
        (NumberLiteral
          (Number "1"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))
        (RParen ")"))
      (Comma ",")
      (TupleExpression
        (Whitespace " ")
        (LParen "(")
        (NumberLiteral
          (Number "3"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "4"))
        (RParen ")")))))"#
  );
}

#[test]
fn sqlite__explain__insert__with_cte__should_parse() {
  assert_tree!(
    SqliteDialect,
    "EXPLAIN INSERT INTO t SELECT id FROM cte",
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
          (Whitespace " ")
          (Identifier "id")))
      (FromClause
        (Whitespace " ")
        (KeywordFrom "FROM")
        (TableExpression
          (Whitespace " ")
          (Identifier "cte"))))))"#
  );
}
