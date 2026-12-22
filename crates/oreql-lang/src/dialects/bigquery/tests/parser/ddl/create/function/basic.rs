use super::*;

/// BigQuery `ANY TYPE` wildcard type for templated UDFs: both tokens parsed inside DataType node
#[test]
fn bigquery__create_function__any_type_param__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE FUNCTION myf(x ANY TYPE) AS (x + 1)",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "myf")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordAny "ANY")
      (Whitespace " ")
      (KeywordType "TYPE")))
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))
    (RParen ")")))"#
  );
}

/// BigQuery CREATE FUNCTION with LANGUAGE sql body
#[test]
fn bigquery__create_function__sql_body__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE FUNCTION add_nums(x INT64, y INT64) RETURNS INT64 LANGUAGE sql AS (x + y)",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "add_nums")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordInt64 "INT64")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "y")
    (DataType
      (Whitespace " ")
      (KeywordInt64 "INT64")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordInt64 "INT64"))
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "sql")
  (Whitespace " ")
  (KeywordAs "AS")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (Whitespace " ")
      (Identifier "y"))
    (RParen ")")))"#
  );
}

/// BigQuery CREATE FUNCTION f(x INT64) RETURNS INT64 AS (expr)
#[test]
fn bigquery__create_function__returns_as_expr__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE FUNCTION f(x INT64) RETURNS INT64 AS (x + 1)",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordInt64 "INT64")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordInt64 "INT64"))
  (Whitespace " ")
  (KeywordAs "AS")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))
    (RParen ")")))"#
  );
}

/// BigQuery CREATE FUNCTION with LANGUAGE js
#[test]
fn bigquery__create_function__language_js__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE FUNCTION f(x INT64) RETURNS STRING LANGUAGE js AS 'return x.toString()'",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordInt64 "INT64")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordString "STRING"))
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "js")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'return x.toString()'"))"#
  );
}

/// BigQuery DROP FUNCTION IF EXISTS
#[test]
fn bigquery__drop_function__if_exists__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "DROP FUNCTION IF EXISTS f",
    r#"(DropFunctionStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "f"))"#
  );
}
