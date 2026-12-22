use super::*;

/// Basic CTE followed by SELECT
#[test]
fn postgres__select__with_cte__should_parse() {
  assert_tree!(
    PostgresDialect,
    "WITH cte AS (SELECT 1 AS a) SELECT a FROM cte",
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
            (AliasExpression
              (NumberLiteral
                (Whitespace " ")
                (Number "1"))
              (Whitespace " ")
              (KeywordAs "AS")
              (Whitespace " ")
              (Identifier "a")))))
      (RParen ")")))
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "cte"))))"#
  );
}

/// Recursive CTE with UNION ALL
#[test]
fn postgres__select__with_recursive_cte__should_parse() {
  assert_tree!(
    PostgresDialect,
    "WITH RECURSIVE nums AS (SELECT 1 AS n UNION ALL SELECT n + 1 FROM nums WHERE n < 10) SELECT n FROM nums",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordRecursive "RECURSIVE")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "nums")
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
              (Identifier "nums")))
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
      (Whitespace " ")
      (Identifier "n")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "nums"))))"#
  );
}

/// Multiple CTEs
#[test]
fn postgres__select__with_multiple_ctes__should_parse() {
  assert_tree!(
    PostgresDialect,
    "WITH a AS (SELECT 1), b AS (SELECT 2) SELECT * FROM a, b",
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
            (NumberLiteral
              (Whitespace " ")
              (Number "1")))))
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
      (Identifier "a"))
    (Comma ",")
    (TableExpression
      (Whitespace " ")
      (Identifier "b"))))"#
  );
}
