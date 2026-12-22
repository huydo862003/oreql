use super::*;

/// LATERAL subquery join via comma
#[test]
fn postgres__select__lateral_join__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t, LATERAL (SELECT b FROM s WHERE s.tid = t.id) sub",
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
      (Identifier "t"))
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
                  (Identifier "b")))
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

#[test]
fn postgres__select__lateral_join_cross__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT t.a, l.b FROM t CROSS JOIN LATERAL (SELECT b FROM s WHERE s.id = t.id) l",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Identifier "a"))
      (Comma ",")
      (DotExpression
        (Whitespace " ")
        (Identifier "l")
        (Dot ".")
        (Identifier "b"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))
      (Whitespace " ")
      (KeywordCross "CROSS")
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
                    (Identifier "b")))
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
              (RParen ")")))
          (Whitespace " ")
          (Identifier "l"))))))"#
  );
}

#[test]
fn postgres__select__lateral_join_left__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT t.a, l.b FROM t LEFT JOIN LATERAL (SELECT b FROM s WHERE s.id = t.id) l ON true",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Identifier "a"))
      (Comma ",")
      (DotExpression
        (Whitespace " ")
        (Identifier "l")
        (Dot ".")
        (Identifier "b"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))
      (Whitespace " ")
      (KeywordLeft "LEFT")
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
                    (Identifier "b")))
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
              (RParen ")")))
          (Whitespace " ")
          (Identifier "l")))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BooleanLiteral
          (Whitespace " ")
          (KeywordTrue "true"))))))"#
  );
}
