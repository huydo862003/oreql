use super::*;

#[test]
fn oracle__subquery__cross_apply__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM dept d CROSS APPLY (SELECT * FROM emp e WHERE e.dept_id = d.id)",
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
    (JoinExpression
      (TableExpression
        (TableAliasExpression
          (Whitespace " ")
          (Identifier "dept")
          (Whitespace " ")
          (Identifier "d")))
      (Whitespace " ")
      (KeywordCross "CROSS")
      (Whitespace " ")
      (KeywordApply "APPLY")
      (TableExpression
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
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
                (TableAliasExpression
                  (Whitespace " ")
                  (Identifier "emp")
                  (Whitespace " ")
                  (Identifier "e"))))
            (WhereClause
              (Whitespace " ")
              (KeywordWhere "WHERE")
              (BinaryExpression
                (DotExpression
                  (Whitespace " ")
                  (Identifier "e")
                  (Dot ".")
                  (Identifier "dept_id"))
                (Operator
                  (Whitespace " ")
                  (Eq "="))
                (DotExpression
                  (Whitespace " ")
                  (Identifier "d")
                  (Dot ".")
                  (Identifier "id")))))
          (RParen ")"))))))"#
  );
}

#[test]
fn oracle__subquery__lateral__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM dept d, LATERAL (SELECT * FROM emp e WHERE e.dept_id = d.id)",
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
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "dept")
        (Whitespace " ")
        (Identifier "d")))
    (Comma ",")
    (TableExpression
      (LateralExpression
        (Whitespace " ")
        (KeywordLateral "LATERAL")
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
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
                (TableAliasExpression
                  (Whitespace " ")
                  (Identifier "emp")
                  (Whitespace " ")
                  (Identifier "e"))))
            (WhereClause
              (Whitespace " ")
              (KeywordWhere "WHERE")
              (BinaryExpression
                (DotExpression
                  (Whitespace " ")
                  (Identifier "e")
                  (Dot ".")
                  (Identifier "dept_id"))
                (Operator
                  (Whitespace " ")
                  (Eq "="))
                (DotExpression
                  (Whitespace " ")
                  (Identifier "d")
                  (Dot ".")
                  (Identifier "id")))))
          (RParen ")"))))))"#
  );
}
