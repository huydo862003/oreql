use super::*;

/// Table alias with AS keyword
#[test]
fn postgres__select__from_table_alias__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT t.a FROM my_table AS t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "t")
      (Dot ".")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (TableReference
          (Whitespace " ")
          (Identifier "my_table"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// Bare table alias without AS keyword
#[test]
fn postgres__select__from_bare_table_alias__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT t.a FROM my_table t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "t")
      (Dot ".")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (TableReference
          (Whitespace " ")
          (Identifier "my_table"))
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// Schema-qualified table reference
#[test]
fn postgres__select__from_schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM myschema.mytable",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "myschema")
        (Dot ".")
        (Identifier "mytable")))))"#
  );
}

/// Subquery in FROM with alias
#[test]
fn postgres__select__from_subquery__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM (SELECT 1 AS a) AS sub",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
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
              (AliasExpression
                (NumberLiteral
                  (Whitespace " ")
                  (Number "1"))
                (Whitespace " ")
                (KeywordAs "AS")
                (Whitespace " ")
                (Identifier "a"))))
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "sub")))))"#
  );
}

/// CROSS JOIN in FROM clause
#[test]
fn postgres__select__from_cross_join__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t CROSS JOIN s",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t")))
      (Whitespace " ")
      (KeywordCross "CROSS")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "s"))))))"#
  );
}
