use super::*;

/// SELECT from a schema-qualified table reference
#[test]
fn sqlite__select_statement__with_schema_qualified_table_in_from__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM main.t",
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
      (DotExpression
        (Whitespace " ")
        (Identifier "main")
        (Dot ".")
        (Identifier "t")))))"#
  );
}

/// SELECT from a table with alias
#[test]
fn sqlite__select_statement__with_aliased_table_in_from__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT t.a FROM t AS alias",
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
        (Identifier "t")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "alias")))))"#
  );
}

/// SELECT from a subquery in FROM clause
#[test]
fn sqlite__select_statement__with_subquery_in_from__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM (SELECT a FROM t) AS sub",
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
                (Whitespace " ")
                (Identifier "a")))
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
        (Identifier "sub")))))"#
  );
}

/// SELECT from a table-valued function using GENERATE_SERIES
#[test]
fn sqlite__select_statement__with_table_valued_function_in_from__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM GENERATE_SERIES(1, 5)",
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
      (CallExpression
        (Whitespace " ")
        (Identifier "GENERATE_SERIES")
        (LParen "(")
        (NumberLiteral
          (Number "1"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "5"))
        (RParen ")")))))"#
  );
}
