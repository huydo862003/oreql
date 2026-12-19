use super::*;

#[test]
fn mysql__insert__with_clause__should_parse() {
  assert_tree!(
    MysqlDialect,
    "WITH cte AS (SELECT id FROM t2) INSERT INTO t1 (id) SELECT id FROM cte",
    r#"(InsertStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "cte")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (ColumnReference
            (Whitespace " ")
            (Identifier "id")))
        (FromClause
          (Whitespace " ")
          (KeywordFrom "FROM")
          (TableExpression
            (TableReference
              (Whitespace " ")
              (Identifier "t2")))))
      (RParen ")")))
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "t1"))
    (Whitespace " ")
    (LParen "(")
    (ColumnReference
      (Identifier "id"))
    (RParen ")"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (ColumnReference
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "cte"))))))"#
  );
}
