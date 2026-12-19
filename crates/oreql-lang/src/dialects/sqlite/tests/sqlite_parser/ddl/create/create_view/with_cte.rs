use super::*;

#[test]
fn sqlite__create_view__with_cte__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE VIEW v_t AS WITH cte AS (SELECT id FROM t) SELECT id FROM cte",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (TableReference
    (Whitespace " ")
    (Identifier "v_t"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (WithClause
      (Whitespace " ")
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
                (Identifier "t")))))
        (RParen ")")))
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
