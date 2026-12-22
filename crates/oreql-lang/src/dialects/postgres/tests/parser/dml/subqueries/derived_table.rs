use super::*;

/// FROM (SELECT ...) AS t: derived table
#[test]
fn postgres__subquery__derived_table__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT * FROM (SELECT 1 AS a) AS t",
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
      (TableAliasExpression
        (SubqueryExpression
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
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

#[test]
fn postgres__derived_table__with_alias__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT d.a FROM (SELECT a, b FROM t WHERE a > 0) d",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "d")
        (Dot ".")
        (Identifier "a"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
            (SelectClause
              (KeywordSelect "SELECT")
              (SelectExpressionList
                (Whitespace " ")
                (Identifier "a")
                (Comma ",")
                (Whitespace " ")
                (Identifier "b")))
            (FromClause
              (Whitespace " ")
              (KeywordFrom "FROM")
              (TableExpression
                (Whitespace " ")
                (Identifier "t")))
            (WhereClause
              (Whitespace " ")
              (KeywordWhere "WHERE")
              (BinaryExpression
                (Whitespace " ")
                (Identifier "a")
                (Operator
                  (Whitespace " ")
                  (Gt ">"))
                (NumberLiteral
                  (Whitespace " ")
                  (Number "0")))))
          (RParen ")"))
        (Whitespace " ")
        (Identifier "d")))))"#
  );
}

#[test]
fn postgres__derived_table__multi_col__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT dt.x, dt.y FROM (SELECT a AS x, b AS y FROM t) AS dt",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "dt")
        (Dot ".")
        (Identifier "x"))
      (Comma ",")
      (DotExpression
        (Whitespace " ")
        (Identifier "dt")
        (Dot ".")
        (Identifier "y"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
            (SelectClause
              (KeywordSelect "SELECT")
              (SelectExpressionList
                (AliasExpression
                  (Whitespace " ")
                  (Identifier "a")
                  (Whitespace " ")
                  (KeywordAs "AS")
                  (Whitespace " ")
                  (Identifier "x"))
                (Comma ",")
                (AliasExpression
                  (Whitespace " ")
                  (Identifier "b")
                  (Whitespace " ")
                  (KeywordAs "AS")
                  (Whitespace " ")
                  (Identifier "y"))))
            (FromClause
              (Whitespace " ")
              (KeywordFrom "FROM")
              (TableExpression
                (Whitespace " ")
                (Identifier "t"))))
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "dt")))))"#
  );
}
