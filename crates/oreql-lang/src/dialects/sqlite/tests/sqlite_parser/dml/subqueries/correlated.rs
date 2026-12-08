use super::*;

/// Correlated subquery referencing outer table in WHERE clause
#[test]
fn correlated_subquery() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM t WHERE a = (SELECT max(a) FROM s WHERE s.id = t.id)",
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
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (SubqueryExpression
        (Whitespace " ")
        (LParen "(")
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (FunctionCall
              (ColumnReference
                (Whitespace " ")
                (Identifier "max"))
              (LParen "(")
              (ColumnReference
                (Identifier "a"))
              (RParen ")")))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableReference
              (Whitespace " ")
              (Identifier "s")))
          (WhereClause
            (Whitespace " ")
            (KeywordWhere "WHERE")
            (BinaryExpression
              (DotExpression
                (ColumnReference
                  (Whitespace " ")
                  (Identifier "s"))
                (Dot ".")
                (Identifier "id"))
              (Operator
                (Whitespace " ")
                (Eq "="))
              (DotExpression
                (ColumnReference
                  (Whitespace " ")
                  (Identifier "t"))
                (Dot ".")
                (Identifier "id")))))
        (RParen ")")))))"#
  );
}
