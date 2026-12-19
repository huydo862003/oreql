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
          (AliasExpression
            (NumberLiteral
              (Whitespace " ")
              (Number "1"))
            (Whitespace " ")
            (KeywordAs "AS")
            (Whitespace " ")
            (Identifier "id"))))
      (RParen ")")))
  (Whitespace " ")
  (KeywordUpdate "UPDATE")
  (TableExpression
    (TableReference
      (Whitespace " ")
      (Identifier "users")))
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
            (ColumnReference
              (Whitespace " ")
              (Identifier "id")))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (TableReference
                (Whitespace " ")
                (Identifier "vals"))))))
      (RParen ")"))))"#
  );
}
