use super::*;

/// Basic inner JOIN with ON condition
#[test]
fn base__select_inner_join() {
  assert_tree!(
    "SELECT a FROM t1 JOIN t2 ON t1.id = t2.id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t1")))
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t2")))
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
            (Identifier "id")))))))"#
  );
}

/// LEFT JOIN with ON condition
#[test]
fn base__select_left_join() {
  assert_tree!(
    "SELECT a FROM t1 LEFT JOIN t2 ON t1.id = t2.id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t1")))
      (Whitespace " ")
      (KeywordLeft "LEFT")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t2")))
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
            (Identifier "id")))))))"#
  );
}

/// CROSS JOIN has no ON or USING clause
#[test]
fn base__select_cross_join() {
  assert_tree!(
    "SELECT a FROM t1 CROSS JOIN t2",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t1")))
      (Whitespace " ")
      (KeywordCross "CROSS")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t2"))))))"#
  );
}

/// JOIN with USING (column list)
#[test]
fn base__select_join_using() {
  assert_tree!(
    "SELECT a FROM t1 JOIN t2 USING (id)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t1")))
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t2")))
      (JoinUsingClause
        (Whitespace " ")
        (KeywordUsing "USING")
        (Whitespace " ")
        (LParen "(")
        (ColumnReference
          (Identifier "id"))
        (RParen ")")))))"#
  );
}

/// LEFT JOIN combined with WHERE clause
#[test]
fn base__select_join_with_where() {
  assert_tree!(
    "SELECT a FROM t1 LEFT JOIN t2 ON t1.id = t2.id WHERE t2.id IS NULL",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t1")))
      (Whitespace " ")
      (KeywordLeft "LEFT")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t2")))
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

/// LATERAL subquery join via comma
#[test]
fn base__select_lateral_join() {
  assert_tree!(
    "SELECT * FROM t, LATERAL (SELECT 1) AS sub",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (StarExpression
      (Whitespace " ")
      (Star "*")))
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
                (NumberLiteral
                  (Whitespace " ")
                  (Number "1"))))
            (RParen ")")))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "sub")))))"#
  );
}
