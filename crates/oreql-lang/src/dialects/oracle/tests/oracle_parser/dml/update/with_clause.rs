use super::*;

#[test]
fn oracle__update__with_clause__should_parse() {
  assert_tree!(
    OracleDialect,
    "WITH cte AS (SELECT id FROM t2) UPDATE t1 SET a = 1",
    r#"(UpdateStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "cte")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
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
              (Identifier "t2")))))
      (RParen ")")))
  (Whitespace " ")
  (KeywordUpdate "UPDATE")
  (TableExpression
    (TableReference
      (Whitespace " ")
      (Identifier "t1")))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (KeywordA "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
