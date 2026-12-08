use super::*;

/// IN subquery in WHERE clause
#[test]
fn in_subquery() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM t WHERE a IN (SELECT a FROM s)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (StarExpression
      (Whitespace " ")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (InExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
      (Whitespace " ")
      (KeywordIn "IN")
      (Whitespace " ")
      (LParen "(")
      (SubqueryExpression
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (ColumnReference
              (Whitespace " ")
              (Identifier "a")))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableReference
              (Whitespace " ")
              (Identifier "s")))))
      (RParen ")"))))"#
  );
}
