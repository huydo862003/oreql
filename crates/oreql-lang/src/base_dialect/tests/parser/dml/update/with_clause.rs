use super::*;

/// UPDATE with CTE
#[test]
fn base__update__with_cte__should_parse() {
  assert_tree!(
    "WITH vals AS (SELECT 1 AS id) UPDATE users SET age = 20 WHERE id IN (SELECT id FROM vals)",
    r#"(UpdateStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "vals")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (SelectExpressionList
            (AliasExpression
              (NumberLiteral
                (Whitespace " ")
                (Number "1"))
              (Whitespace " ")
              (KeywordAs "AS")
              (Whitespace " ")
              (Identifier "id")))))
      (RParen ")")))
  (Whitespace " ")
  (KeywordUpdate "UPDATE")
  (TableExpression
    (Whitespace " ")
    (Identifier "users"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "age")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "20"))))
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
              (Identifier "vals")))))
      (RParen ")"))))"#
  );
}

#[test]
fn base__update__with_multi_cte__should_parse() {
  assert_tree!(
    "WITH a AS (SELECT 1 AS id) UPDATE t SET v = 0 WHERE id IN (SELECT id FROM a)",
    r#"(UpdateStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "a")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (SelectExpressionList
            (AliasExpression
              (NumberLiteral
                (Whitespace " ")
                (Number "1"))
              (Whitespace " ")
              (KeywordAs "AS")
              (Whitespace " ")
              (Identifier "id")))))
      (RParen ")")))
  (Whitespace " ")
  (KeywordUpdate "UPDATE")
  (TableExpression
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "v")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "0"))))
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
              (Identifier "a")))))
      (RParen ")"))))"#
  );
}
