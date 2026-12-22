use super::*;

#[test]
fn hive__subquery__derived_table__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"SELECT * FROM (SELECT 1 AS a) AS t"#,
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
fn hive__subquery__derived_table_no_alias__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"SELECT a FROM (SELECT id AS a FROM t2) sub"#,
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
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
                  (Identifier "id")
                  (Whitespace " ")
                  (KeywordAs "AS")
                  (Whitespace " ")
                  (Identifier "a"))))
            (FromClause
              (Whitespace " ")
              (KeywordFrom "FROM")
              (TableExpression
                (Whitespace " ")
                (Identifier "t2"))))
          (RParen ")"))
        (Whitespace " ")
        (Identifier "sub")))))"#
  );
}
