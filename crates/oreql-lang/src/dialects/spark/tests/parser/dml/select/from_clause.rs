use super::*;

/// Spark UNNEST table function (parsed as call expression with column alias)
#[test]
fn spark__select__unnest__should_parse() {
  assert_tree!(
    SparkDialect,
    "SELECT * FROM UNNEST(ARRAY(1,2,3)) AS t(col)",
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
        (CallExpression
          (Whitespace " ")
          (Identifier "UNNEST")
          (LParen "(")
          (ArrayExpression
            (KeywordArray "ARRAY")
            (LParen "(")
            (NumberLiteral
              (Number "1"))
            (Comma ",")
            (NumberLiteral
              (Number "2"))
            (Comma ",")
            (NumberLiteral
              (Number "3"))
            (RParen ")"))
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "t")
        (LParen "(")
        (Identifier "col")
        (RParen ")")))))"#
  );
}

/// Spark direct parquet file reference in FROM clause (format-prefixed path)
#[test]
fn spark__select__parquet_file_reference__should_parse() {
  assert_tree!(
    SparkDialect,
    "SELECT * FROM parquet.`/path/to/file`",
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
        (Identifier "parquet")
        (Dot ".")
        (Identifier "`/path/to/file`")))))"#
  );
}

/// Spark JSON_TABLE(doc, path COLUMNS (...)) JSON table function in FROM clause
#[test]
fn spark__select__json_table__should_parse() {
  assert_tree!(
    SparkDialect,
    "SELECT * FROM JSON_TABLE(doc, '$.items[*]' COLUMNS (name VARCHAR PATH '$.name'))",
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
          (Identifier "name")
          (DataType
            (Whitespace " ")
            (KeywordVarchar "VARCHAR"))
          (Whitespace " ")
          (Identifier "PATH")
          (Whitespace " ")
          (String "'$.name'"))
        (RParen ")")
        (RParen ")")))))"#
  );
}
