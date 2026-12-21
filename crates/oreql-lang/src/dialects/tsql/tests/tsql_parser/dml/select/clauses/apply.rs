use super::*;

#[test]
fn tsql__select__outer_apply__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM dept d OUTER APPLY (SELECT * FROM emp e WHERE e.dept_id = d.id) x",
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
      (KeywordOuter "OUTER")
      (Whitespace " ")
      (KeywordApply "APPLY")
      (TableExpression
        (TableAliasExpression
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
            (RParen ")"))
          (Whitespace " ")
          (Identifier "x"))))))"#
  );
}
