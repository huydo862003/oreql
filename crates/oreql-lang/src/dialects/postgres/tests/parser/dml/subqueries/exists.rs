use super::*;

/// EXISTS in WHERE clause
#[test]
fn postgres__subquery__exists_in_where__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t WHERE EXISTS (SELECT 1 FROM s WHERE s.id = t.id)",
    r#"(SelectStatement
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
        (RParen ")")))))"#
  );
}

#[test]
fn postgres__exists__not_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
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

#[test]
fn postgres__exists__correlated__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT * FROM t WHERE EXISTS (SELECT 1 FROM s WHERE s.t_id = t.id AND s.active = true)",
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
              (BinaryExpression
                (DotExpression
                  (Whitespace " ")
                  (Identifier "s")
                  (Dot ".")
                  (Identifier "t_id"))
                (Operator
                  (Whitespace " ")
                  (Eq "="))
                (DotExpression
                  (Whitespace " ")
                  (Identifier "t")
                  (Dot ".")
                  (Identifier "id")))
              (Operator
                (Whitespace " ")
                (KeywordAnd "AND"))
              (BinaryExpression
                (DotExpression
                  (Whitespace " ")
                  (Identifier "s")
                  (Dot ".")
                  (Identifier "active"))
                (Operator
                  (Whitespace " ")
                  (Eq "="))
                (BooleanLiteral
                  (Whitespace " ")
                  (KeywordTrue "true"))))))
        (RParen ")")))))"#
  );
}
