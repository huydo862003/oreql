use super::*;

/// UPDATE with CTE
#[test]
fn postgres__update__with_cte__should_parse() {
  assert_tree!(
    PostgresDialect,
    "WITH src AS (SELECT 1 AS val) UPDATE t SET a = val FROM src",
    r#"(UpdateStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "src")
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
            (Identifier "val"))))
      (RParen ")")))
  (Whitespace " ")
  (KeywordUpdate "UPDATE")
  (TableExpression
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (Identifier "val")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "src")))))"#
  );
}
