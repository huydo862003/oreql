use super::*;

/// INSERT with CTE
#[test]
fn postgres__insert__with_cte__should_parse() {
  assert_tree!(
    PostgresDialect,
    "WITH vals AS (SELECT 1 AS id) INSERT INTO t (id) SELECT id FROM vals",
    r#"(InsertStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "vals")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (AliasExpression
            (NumberLiteral
              (Whitespace " ")
              (Number "1"))
            (Whitespace " ")
            (KeywordAs "AS")
            (Whitespace " ")
            (Identifier "id"))))
      (RParen ")")))
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))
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
          (Identifier "vals"))))))"#
  );
}
