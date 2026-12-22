use super::*;

/// Snowflake INSERT INTO ... (cols) VALUES (...) with single and multi-row forms
#[test]
fn snowflake__insert__values__should_parse() {
  // multi-row
  assert_tree!(
    SnowflakeDialect,
    "INSERT INTO t VALUES (1, 'a'), (2, 'b')",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'a'"))
      (RParen ")"))
    (Comma ",")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "2"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'b'"))
      (RParen ")"))))"#
  );
  // with column list
  assert_tree!(
    SnowflakeDialect,
    "INSERT INTO t (id, name) VALUES (1, 'alice')",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (Comma ",")
    (Whitespace " ")
    (Identifier "name")
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'alice'"))
      (RParen ")"))))"#
  );
}

/// Snowflake INSERT INTO DEFAULT VALUES and SELECT variants
#[test]
fn snowflake__insert__default_values__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "INSERT INTO t DEFAULT VALUES",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (ValuesClause
    (Whitespace " ")
    (KeywordDefault "DEFAULT")
    (Whitespace " ")
    (KeywordValues "VALUES")))"#
  );
}

/// Snowflake INSERT INTO ... SELECT
#[test]
fn snowflake__insert__select__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "INSERT INTO t SELECT id FROM src",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "src")))))"#
  );
}

/// Snowflake INSERT OVERWRITE INTO with SELECT source
#[test]
fn snowflake__insert__overwrite__select__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "INSERT OVERWRITE INTO t SELECT id FROM src",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOverwrite "OVERWRITE")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "src")))))"#
  );
}

/// Snowflake INSERT OVERWRITE INTO AS alias DELETING WHERE ... SELECT (custom incremental)
#[test]
fn snowflake__insert__overwrite__deleting__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "INSERT OVERWRITE INTO t AS a DELETING WHERE (a.id = 1) SELECT id FROM src",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOverwrite "OVERWRITE")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableAliasExpression
      (Whitespace " ")
      (Identifier "t")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (Identifier "a")))
  (DeletingWhereClause
    (Whitespace " ")
    (KeywordDeleting "DELETING")
    (WhereClause
      (Whitespace " ")
      (KeywordWhere "WHERE")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (BinaryExpression
          (DotExpression
            (Identifier "a")
            (Dot ".")
            (Identifier "id"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (NumberLiteral
            (Whitespace " ")
            (Number "1")))
        (RParen ")"))))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "src")))))"#
  );
}

/// Snowflake INSERT OVERWRITE INTO: replaces existing data in the table
#[test]
fn snowflake__insert__overwrite__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "INSERT OVERWRITE INTO t VALUES (1)",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOverwrite "OVERWRITE")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")"))))"#
  );
}
