use super::*;

#[test]
fn oracle__update__returning__should_parse() {
  assert_tree!(
    OracleDialect,
    "UPDATE t SET col = 1 WHERE id = 2 RETURNING col INTO v_col",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "col")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "2"))))
  (ReturningClause
    (Whitespace " ")
    (KeywordReturning "RETURNING")
    (Whitespace " ")
    (Identifier "col"))
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "v_col")))"#
  );
}

#[test]
fn oracle__update__tuple_subquery__should_parse() {
  assert_tree!(
    OracleDialect,
    "UPDATE t SET (a, b) = (SELECT x, y FROM s WHERE s.id = t.id)",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (TupleExpression
        (Whitespace " ")
        (LParen "(")
        (KeywordA "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")
        (RParen ")"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (SubqueryExpression
        (Whitespace " ")
        (LParen "(")
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (Whitespace " ")
              (Identifier "x")
              (Comma ",")
              (Whitespace " ")
              (Identifier "y")))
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
fn oracle__update__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "UPDATE users SET name = 'bob' WHERE id = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (Whitespace " ")
    (Identifier "users"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "name")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'bob'"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
