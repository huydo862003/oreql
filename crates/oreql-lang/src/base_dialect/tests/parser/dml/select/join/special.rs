use super::*;

/// CROSS JOIN has no ON or USING clause
#[test]
fn base__select__cross_join__should_parse() {
  assert_tree!(
    "SELECT a FROM t1 CROSS JOIN t2",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t1"))
      (Whitespace " ")
      (KeywordCross "CROSS")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "t2")))))"#
  );
}

/// NATURAL JOIN has no ON or USING clause
#[test]
fn base__select__natural_join__should_parse() {
  assert_tree!(
    "SELECT a FROM t1 NATURAL JOIN t2",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t1"))
      (Whitespace " ")
      (KeywordNatural "NATURAL")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "t2")))))"#
  );
}

/// JOIN with USING (column list)
#[test]
fn base__select__join_using__should_parse() {
  assert_tree!(
    "SELECT a FROM t1 JOIN t2 USING (id)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t1"))
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "t2"))
      (JoinUsingClause
        (Whitespace " ")
        (KeywordUsing "USING")
        (Whitespace " ")
        (LParen "(")
        (Identifier "id")
        (RParen ")")))))"#
  );
}

/// LEFT JOIN combined with WHERE clause
#[test]
fn base__select__join_with_where__should_parse() {
  assert_tree!(
    "SELECT a FROM t1 LEFT JOIN t2 ON t1.id = t2.id WHERE t2.id IS NULL",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t1"))
      (Whitespace " ")
      (KeywordLeft "LEFT")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "t2"))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "t1")
            (Dot ".")
            (Identifier "id"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (DotExpression
            (Whitespace " ")
            (Identifier "t2")
            (Dot ".")
            (Identifier "id"))))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (IsExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "t2")
        (Dot ".")
        (Identifier "id"))
      (Whitespace " ")
      (KeywordIs "IS")
      (NullLiteral
        (Whitespace " ")
        (KeywordNull "NULL")))))"#
  );
}

/// JOIN LATERAL subquery as explicit join
#[test]
fn base__select__join_lateral__should_parse() {
  assert_tree!(
    "SELECT a FROM t JOIN LATERAL (SELECT 1) sub ON TRUE",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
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
                    (NumberLiteral
                      (Whitespace " ")
                      (Number "1")))))
              (RParen ")")))
          (Whitespace " ")
          (Identifier "sub")))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BooleanLiteral
          (Whitespace " ")
          (KeywordTrue "TRUE"))))))"#
  );
}

/// LATERAL subquery join via comma
#[test]
fn base__select__lateral_join__should_parse() {
  assert_tree!(
    "SELECT * FROM t, LATERAL (SELECT 1) AS sub",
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
                  (NumberLiteral
                    (Whitespace " ")
                    (Number "1")))))
            (RParen ")")))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "sub")))))"#
  );
}
