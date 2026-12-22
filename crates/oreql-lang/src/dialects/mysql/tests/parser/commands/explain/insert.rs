use super::*;

#[test]
fn mysql__explain__insert__should_parse() {
  assert_tree!(
    MysqlDialect,
    "EXPLAIN INSERT INTO users (id) VALUES (1)",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (InsertStatement
    (Whitespace " ")
    (KeywordInsert "INSERT")
    (IntoClause
      (Whitespace " ")
      (KeywordInto "INTO")
      (Whitespace " ")
      (Identifier "users")
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")"))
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
fn mysql__explain__insert_values__should_parse() {
  assert_tree!(
    MysqlDialect,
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
fn mysql__explain__insert_select__should_parse() {
  assert_tree!(
    MysqlDialect,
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
