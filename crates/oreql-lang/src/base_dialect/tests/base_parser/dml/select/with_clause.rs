use super::*;

/// WITH/CTE clause: basic CTE followed by SELECT
#[test]
fn base__select_with_cte() {
  assert_tree!(
    "WITH cte AS (SELECT 1) SELECT * FROM cte",
    r#"(SelectStatement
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
          (NumberLiteral
            (Whitespace " ")
            (Number "1"))))
      (RParen ")")))
  (SelectClause
    (Whitespace " ")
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
        (Identifier "cte")))))"#
  );
}

/// WITH/CTE clause: CTE with explicit column list
#[test]
fn base__select_with_cte_columns() {
  assert_tree!(
    "WITH cte (a, b) AS (SELECT 1, 2) SELECT * FROM cte",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "cte")
      (Whitespace " ")
      (LParen "(")
      (ColumnReference
        (Identifier "a"))
      (Comma ",")
      (ColumnReference
        (Whitespace " ")
        (Identifier "b"))
      (RParen ")")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (NumberLiteral
            (Whitespace " ")
            (Number "1"))
          (Comma ",")
          (NumberLiteral
            (Whitespace " ")
            (Number "2"))))
      (RParen ")")))
  (SelectClause
    (Whitespace " ")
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
        (Identifier "cte")))))"#
  );
}
