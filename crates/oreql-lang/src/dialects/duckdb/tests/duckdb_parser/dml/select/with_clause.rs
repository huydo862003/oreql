use super::*;

#[test]
fn duckdb__select__with__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "WITH cte AS (SELECT id FROM t) SELECT * FROM cte",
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
          (SelectExpressionList
            (Whitespace " ")
            (Identifier "id")))
        (FromClause
          (Whitespace " ")
          (KeywordFrom "FROM")
          (TableExpression
            (Whitespace " ")
            (Identifier "t"))))
      (RParen ")")))
  (SelectClause
    (Whitespace " ")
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
      (Identifier "cte"))))"#
  );
}

#[test]
fn duckdb__select__with__recursive__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "WITH RECURSIVE cte AS (SELECT 1 AS n UNION ALL SELECT n + 1 FROM cte WHERE n < 10) SELECT * FROM cte",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordRecursive "RECURSIVE")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "cte")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (UnionExpression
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
                (Identifier "n")))))
        (Whitespace " ")
        (KeywordUnion "UNION")
        (SetQuantifier
          (Whitespace " ")
          (KeywordAll "ALL"))
        (SelectStatement
          (SelectClause
            (Whitespace " ")
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (BinaryExpression
                (Whitespace " ")
                (Identifier "n")
                (Operator
                  (Whitespace " ")
                  (Plus "+"))
                (NumberLiteral
                  (Whitespace " ")
                  (Number "1")))))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (Whitespace " ")
              (Identifier "cte")))
          (WhereClause
            (Whitespace " ")
            (KeywordWhere "WHERE")
            (BinaryExpression
              (Whitespace " ")
              (Identifier "n")
              (Operator
                (Whitespace " ")
                (Lt "<"))
              (NumberLiteral
                (Whitespace " ")
                (Number "10"))))))
      (RParen ")")))
  (SelectClause
    (Whitespace " ")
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
      (Identifier "cte"))))"#
  );
}

#[test]
fn duckdb__select__with__multiple_ctes__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "WITH a AS (SELECT 1 AS x), b AS (SELECT x + 1 AS y FROM a) SELECT * FROM b",
    r#"(SelectStatement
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
              (Identifier "x")))))
      (RParen ")"))
    (Comma ",")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "b")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (SelectExpressionList
            (AliasExpression
              (BinaryExpression
                (Whitespace " ")
                (Identifier "x")
                (Operator
                  (Whitespace " ")
                  (Plus "+"))
                (NumberLiteral
                  (Whitespace " ")
                  (Number "1")))
              (Whitespace " ")
              (KeywordAs "AS")
              (Whitespace " ")
              (Identifier "y"))))
        (FromClause
          (Whitespace " ")
          (KeywordFrom "FROM")
          (TableExpression
            (Whitespace " ")
            (Identifier "a"))))
      (RParen ")")))
  (SelectClause
    (Whitespace " ")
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
      (Identifier "b"))))"#
  );
}

#[test]
fn duckdb__select__with__column_list__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "WITH cte(a, b) AS (SELECT 1, 2) SELECT * FROM cte",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "cte")
      (LParen "(")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")
      (RParen ")")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (SelectExpressionList
            (NumberLiteral
              (Whitespace " ")
              (Number "1"))
            (Comma ",")
            (NumberLiteral
              (Whitespace " ")
              (Number "2")))))
      (RParen ")")))
  (SelectClause
    (Whitespace " ")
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
      (Identifier "cte"))))"#
  );
}
