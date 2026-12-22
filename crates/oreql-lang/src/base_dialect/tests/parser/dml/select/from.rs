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

/// UNNEST in FROM clause: unnesting an array into rows
#[test]
fn base__select__from_unnest__should_parse() {
  assert_tree!(
    "SELECT a FROM UNNEST(arr) AS t(a)",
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
        (UnnestExpression
          (Whitespace " ")
          (KeywordUnnest "UNNEST")
          (LParen "(")
          (Identifier "arr")
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "t")
        (LParen "(")
        (Identifier "a")
        (RParen ")")))))"#
  );
}

/// LATERAL subquery in FROM clause: correlated subquery materialized per-row
#[test]
fn base__select__from_lateral_subquery__should_parse() {
  assert_tree!(
    "SELECT t.id, s.val FROM t, LATERAL (SELECT val FROM sub WHERE sub.tid = t.id) AS s",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Identifier "id"))
      (Comma ",")
      (DotExpression
        (Whitespace " ")
        (Identifier "s")
        (Dot ".")
        (Identifier "val"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))
    (Comma ",")
    (TableExpression
      (TableAliasExpression
        (LateralExpression
          (Whitespace " ")
          (KeywordLateral "LATERAL")
          (SubqueryExpression
            (Whitespace " ")
            (LParen "(")
            (SelectStatement
              (SelectClause
                (KeywordSelect "SELECT")
                (SelectExpressionList
                  (Whitespace " ")
                  (Identifier "val")))
              (FromClause
                (Whitespace " ")
                (KeywordFrom "FROM")
                (TableExpression
                  (Whitespace " ")
                  (Identifier "sub")))
              (WhereClause
                (Whitespace " ")
                (KeywordWhere "WHERE")
                (BinaryExpression
                  (DotExpression
                    (Whitespace " ")
                    (Identifier "sub")
                    (Dot ".")
                    (Identifier "tid"))
                  (Operator
                    (Whitespace " ")
                    (Eq "="))
                  (DotExpression
                    (Whitespace " ")
                    (Identifier "t")
                    (Dot ".")
                    (Identifier "id")))))
            (RParen ")")))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}

/// TABLESAMPLE in FROM clause for random row sampling
#[test]
fn base__select__from_tablesample__should_parse() {
  assert_tree!(
    "SELECT * FROM t TABLESAMPLE BERNOULLI (10)",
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
      (TableSampleExpression
        (Whitespace " ")
        (Identifier "t")
        (TableSampleClause
          (Whitespace " ")
          (KeywordTableSample "TABLESAMPLE")
          (Whitespace " ")
          (Identifier "BERNOULLI")
          (Whitespace " ")
          (LParen "(")
          (NumberLiteral
            (Number "10"))
          (RParen ")"))))))"#
  );
}

/// JSON_TABLE in FROM clause - ISO SQL T821 JSON table function
#[test]
fn base__from__json_table__should_parse() {
  assert_tree!(
    "SELECT * FROM JSON_TABLE(doc, '$.items[*]' COLUMNS (id INT PATH '$.id', name VARCHAR PATH '$.name'))",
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
      (JsonTableExpression
        (Whitespace " ")
        (KeywordJsonTable "JSON_TABLE")
        (LParen "(")
        (Identifier "doc")
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'$.items[*]'"))
        (Whitespace " ")
        (KeywordColumns "COLUMNS")
        (Whitespace " ")
        (LParen "(")
        (ColumnDefinition
          (Identifier "id")
          (DataType
            (Whitespace " ")
            (KeywordInt "INT"))
          (Whitespace " ")
          (KeywordPath "PATH")
          (StringLiteral
            (Whitespace " ")
            (String "'$.id'")))
        (Comma ",")
        (ColumnDefinition
          (Whitespace " ")
          (Identifier "name")
          (DataType
            (Whitespace " ")
            (KeywordVarchar "VARCHAR"))
          (Whitespace " ")
          (KeywordPath "PATH")
          (StringLiteral
            (Whitespace " ")
            (String "'$.name'")))
        (RParen ")")
        (RParen ")")))))"#
  );
}

/// Multi-argument UNNEST(arr1, arr2) (Trino)
#[test]
fn base__select__from_unnest_multi_arg__should_parse() {
  assert_tree!(
    "SELECT * FROM UNNEST(a, b)",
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
      (UnnestExpression
        (Whitespace " ")
        (KeywordUnnest "UNNEST")
        (LParen "(")
        (Identifier "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")
        (RParen ")")))))"#
  );
}
