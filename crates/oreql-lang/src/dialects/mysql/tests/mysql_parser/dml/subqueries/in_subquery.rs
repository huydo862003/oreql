use super::*;

/// ANY subquery in WHERE clause
#[test]
fn mysql__select__any_subquery__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT * FROM t WHERE x > ANY (SELECT y FROM s)",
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
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (AnyExpression
        (Whitespace " ")
        (KeywordAny "ANY")
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
            (SelectClause
              (KeywordSelect "SELECT")
              (SelectExpressionList
                (Whitespace " ")
                (Identifier "y")))
            (FromClause
              (Whitespace " ")
              (KeywordFrom "FROM")
              (TableExpression
                (Whitespace " ")
                (Identifier "s"))))
          (RParen ")"))))))"#
  );
}

/// ALL subquery in WHERE clause
#[test]
fn mysql__select__all_subquery__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT * FROM t WHERE x > ALL (SELECT y FROM s)",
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
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (AllExpression
        (Whitespace " ")
        (KeywordAll "ALL")
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
            (SelectClause
              (KeywordSelect "SELECT")
              (SelectExpressionList
                (Whitespace " ")
                (Identifier "y")))
            (FromClause
              (Whitespace " ")
              (KeywordFrom "FROM")
              (TableExpression
                (Whitespace " ")
                (Identifier "s"))))
          (RParen ")"))))))"#
  );
}

/// IN subquery in WHERE clause
#[test]
fn mysql__select__in_subquery__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT * FROM t WHERE a IN (SELECT a FROM s)",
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
      (Identifier "a")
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
              (Identifier "a")))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (Whitespace " ")
              (Identifier "s")))))
      (RParen ")"))))"#
  );
}
