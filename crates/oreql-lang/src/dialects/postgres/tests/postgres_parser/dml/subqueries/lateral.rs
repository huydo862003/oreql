use super::*;

/// LATERAL subquery in FROM clause
#[test]
fn postgres__subquery__lateral_in_from__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a, sub.b FROM t, LATERAL (SELECT b FROM s WHERE s.tid = t.id) sub",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "sub")
      (Dot ".")
      (Identifier "b")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t")))
    (Comma ",")
    (TableExpression
      (TableAliasExpression
        (LateralExpression
          (Whitespace " ")
          (KeywordLateral "LATERAL")
          (SubqueryExpression
            (Whitespace " ")
            (LParen "(")
            (SelectStatement
              (SelectClause
                (KeywordSelect "SELECT")
                (ColumnReference
                  (Whitespace " ")
                  (Identifier "b")))
              (FromClause
                (Whitespace " ")
                (KeywordFrom "FROM")
                (TableExpression
                  (TableReference
                    (Whitespace " ")
                    (Identifier "s"))))
              (WhereClause
                (Whitespace " ")
                (KeywordWhere "WHERE")
                (BinaryExpression
                  (DotExpression
                    (Whitespace " ")
                    (Identifier "s")
                    (Dot ".")
                    (Identifier "tid"))
                  (Operator
                    (Whitespace " ")
                    (Eq "="))
                  (DotExpression
                    (Whitespace " ")
                    (Identifier "t")
                    (Dot ".")
                    (Identifier "id")))))
            (RParen ")")))
        (Whitespace " ")
        (Identifier "sub")))))"#
  );
}

/// EXISTS with LATERAL subquery
#[test]
fn postgres__subquery__exists_lateral__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t WHERE EXISTS (SELECT 1 FROM LATERAL (SELECT b FROM s WHERE s.tid = t.id) sub)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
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
            (NumberLiteral
              (Whitespace " ")
              (Number "1")))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (TableAliasExpression
                (LateralExpression
                  (Whitespace " ")
                  (KeywordLateral "LATERAL")
                  (SubqueryExpression
                    (Whitespace " ")
                    (LParen "(")
                    (SelectStatement
                      (SelectClause
                        (KeywordSelect "SELECT")
                        (ColumnReference
                          (Whitespace " ")
                          (Identifier "b")))
                      (FromClause
                        (Whitespace " ")
                        (KeywordFrom "FROM")
                        (TableExpression
                          (TableReference
                            (Whitespace " ")
                            (Identifier "s"))))
                      (WhereClause
                        (Whitespace " ")
                        (KeywordWhere "WHERE")
                        (BinaryExpression
                          (DotExpression
                            (Whitespace " ")
                            (Identifier "s")
                            (Dot ".")
                            (Identifier "tid"))
                          (Operator
                            (Whitespace " ")
                            (Eq "="))
                          (DotExpression
                            (Whitespace " ")
                            (Identifier "t")
                            (Dot ".")
                            (Identifier "id")))))
                    (RParen ")")))
                (Whitespace " ")
                (Identifier "sub")))))
        (RParen ")")))))"#
  );
}
