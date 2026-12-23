use super::*;

#[test]
fn redshift__select__lateral_join__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT t.id, s.val FROM t JOIN LATERAL (SELECT val FROM src WHERE src.id = t.id) s ON TRUE",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Identifier "id"))
      (Comma ",")
      (DotExpression
        (Whitespace " ")
        (Identifier "s")
        (Dot ".")
        (Identifier "val"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))
      (Whitespace " ")
      (KeywordJoin "JOIN")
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
                  (SelectExpressionList
                    (Whitespace " ")
                    (Identifier "val")))
                (FromClause
                  (Whitespace " ")
                  (KeywordFrom "FROM")
                  (TableExpression
                    (Whitespace " ")
                    (Identifier "src")))
                (WhereClause
                  (Whitespace " ")
                  (KeywordWhere "WHERE")
                  (BinaryExpression
                    (DotExpression
                      (Whitespace " ")
                      (Identifier "src")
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
              (RParen ")")))
          (Whitespace " ")
          (Identifier "s")))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BooleanLiteral
          (Whitespace " ")
          (KeywordTrue "TRUE"))))))"#
  );
}

#[test]
fn redshift__select__lateral_subquery__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT a.id, b.val FROM t a, LATERAL (SELECT val FROM s WHERE s.id = a.id) b",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "a")
        (Dot ".")
        (Identifier "id"))
      (Comma ",")
      (DotExpression
        (Whitespace " ")
        (Identifier "b")
        (Dot ".")
        (Identifier "val"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "t")
        (Whitespace " ")
        (Identifier "a")))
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
                (SelectExpressionList
                  (Whitespace " ")
                  (Identifier "val")))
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
                    (Identifier "a")
                    (Dot ".")
                    (Identifier "id")))))
            (RParen ")")))
        (Whitespace " ")
        (Identifier "b")))))"#
  );
}
