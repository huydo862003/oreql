use super::*;

#[test]
fn tsql__subquery__in_subquery__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM t WHERE id IN (SELECT id FROM t2)",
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
    (InExpression
      (Whitespace " ")
      (Identifier "id")
      (Whitespace " ")
      (KeywordIn "IN")
      (Whitespace " ")
      (LParen "(")
      (SubqueryExpression
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (Whitespace " ")
              (Identifier "id")))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (Whitespace " ")
              (Identifier "t2")))))
      (RParen ")"))))"#
  );
}
