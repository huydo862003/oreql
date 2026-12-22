use super::*;

/// Databricks CREATE FUNCTION f(x INT) RETURNS INT RETURN x + 1 (SQL UDF)
#[test]
fn databricks__create_function__sql_udf__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE FUNCTION f(x INT) RETURNS INT RETURN x + 1",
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
      (KeywordInt "INT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (KeywordReturn "RETURN")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Plus "+"))
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}

/// Databricks DROP FUNCTION [IF EXISTS] f
#[test]
fn databricks__drop_function__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "DROP FUNCTION f",
    r#"(DropFunctionStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f"))"#
  );
  assert_tree!(
    DatabricksDialect,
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

/// Databricks CREATE FUNCTION f AS 'class' USING JAR 'path' (Hive-compatible external UDF)
#[test]
fn databricks__create_function__external_udf__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE FUNCTION f AS 'com.example.MyUDF' USING JAR '/path/to/jar'",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'com.example.MyUDF'")
  (Whitespace " ")
  (KeywordUsing "USING")
  (Whitespace " ")
  (Identifier "JAR")
  (StringLiteral
    (Whitespace " ")
    (String "'/path/to/jar'")))"#
  );
}
