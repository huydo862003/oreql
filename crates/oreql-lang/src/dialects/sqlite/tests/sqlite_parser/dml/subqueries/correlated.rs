use super::*;

/// Correlated subquery referencing outer table in WHERE clause
#[test]
fn sqlite__select__correlated_subquery__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM t WHERE a = (SELECT max(a) FROM s WHERE s.id = t.id)",
    r#"(SelectStatement
  (SelectClause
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
      (SubqueryExpression
        (Whitespace " ")
        (LParen "(")
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (CallExpression
                (Whitespace " ")
                (Identifier "max")
                (LParen "(")
                (Identifier "a")
                (RParen ")"))))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (Whitespace " ")
              (Identifier "s")))
          (WhereClause
            (Whitespace " ")
            (KeywordWhere "WHERE")
            (BinaryExpression
              (DotExpression
                (Whitespace " ")
                (Identifier "s")
                (Dot ".")
                (Identifier "id"))
              (Operator
                (Whitespace " ")
                (Eq "="))
              (DotExpression
                (Whitespace " ")
                (Identifier "t")
                (Dot ".")
                (Identifier "id")))))
        (RParen ")")))))"#
  );
}
