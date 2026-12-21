use super::*;

/// Table alias in FROM: `table AS alias`
#[test]
fn base__select__from_with_table_alias__should_parse() {
  assert_tree!(
    "SELECT t.a FROM my_table AS t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Identifier "a"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "my_table")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// Bare table alias without AS keyword
#[test]
fn base__select__from_with_bare_table_alias__should_parse() {
  assert_tree!(
    "SELECT t.a FROM my_table t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Identifier "a"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "my_table")
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// Schema-qualified table reference in FROM
#[test]
fn base__select__from_with_schema_qualified_table__should_parse() {
  assert_tree!(
    "SELECT a FROM myschema.mytable",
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
      (DotExpression
        (Whitespace " ")
        (Identifier "myschema")
        (Dot ".")
        (Identifier "mytable")))))"#
  );
}

/// Subquery in FROM with alias
#[test]
fn base__select__from_with_subquery__should_parse() {
  assert_tree!(
    "SELECT a FROM (SELECT 1 AS a) AS sub",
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
        (Identifier "sub")))))"#
  );
}

/// Subquery in FROM with star select
#[test]
fn base__select__from_with_subquery_star__should_parse() {
  assert_tree!(
    "SELECT * FROM (SELECT 1) AS sub",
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
                (NumberLiteral
                  (Whitespace " ")
                  (Number "1")))))
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "sub")))))"#
  );
}
