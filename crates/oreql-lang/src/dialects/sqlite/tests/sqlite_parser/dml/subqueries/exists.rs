use super::*;

/// EXISTS subquery in WHERE clause
#[test]
fn sqlite__select__exists_subquery__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM t WHERE EXISTS (SELECT 1)",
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
    (ExistsExpression
      (Whitespace " ")
      (KeywordExists "EXISTS")
      (SubqueryExpression
        (Whitespace " ")
        (LParen "(")
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (NumberLiteral
                (Whitespace " ")
                (Number "1")))))
        (RParen ")")))))"#
  );
}

/// NOT EXISTS subquery with correlated WHERE condition
#[test]
fn sqlite__select__not_exists_subquery__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM t WHERE NOT EXISTS (SELECT 1 FROM s WHERE s.id = t.id)",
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
    (UnaryExpression
      (Operator
        (Whitespace " ")
        (KeywordNot "NOT"))
      (ExistsExpression
        (Whitespace " ")
        (KeywordExists "EXISTS")
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
            (SelectClause
              (KeywordSelect "SELECT")
              (SelectExpressionList
                (NumberLiteral
                  (Whitespace " ")
                  (Number "1"))))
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
          (RParen ")"))))))"#
  );
}
