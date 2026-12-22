use super::*;

/// Snowflake `CREATE OR REPLACE PROCEDURE p(x VARCHAR) RETURNS VARCHAR LANGUAGE SQL AS $$ BEGIN RETURN x - END $$`
#[test]
fn snowflake__ddl__create_procedure__or_replace_sql_heredoc__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE OR REPLACE PROCEDURE p(x VARCHAR) RETURNS VARCHAR LANGUAGE SQL AS $$ BEGIN RETURN x; END $$",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordVarchar "VARCHAR"))
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "SQL")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ BEGIN RETURN x; END $$"))"#
  );
}

/// Snowflake CREATE PROCEDURE with LANGUAGE JAVASCRIPT AS heredoc
#[test]
fn snowflake__create_procedure__javascript__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE PROCEDURE p(x FLOAT) RETURNS FLOAT LANGUAGE JAVASCRIPT AS $$return x;$$",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordFloat "FLOAT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordFloat "FLOAT"))
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "JAVASCRIPT")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$return x;$$"))"#
  );
}

/// Snowflake CREATE PROCEDURE with LANGUAGE PYTHON + RUNTIME_VERSION + HANDLER + PACKAGES
#[test]
fn snowflake__create_procedure__python__runtime_handler_packages__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE PROCEDURE p(x FLOAT) RETURNS FLOAT LANGUAGE PYTHON RUNTIME_VERSION='3.11' HANDLER='fn' PACKAGES=('numpy') AS 'return x'",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordFloat "FLOAT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordFloat "FLOAT"))
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "PYTHON")
  (Whitespace " ")
  (Identifier "RUNTIME_VERSION")
  (Eq "=")
  (StringLiteral
    (String "'3.11'"))
  (Whitespace " ")
  (Identifier "HANDLER")
  (Eq "=")
  (StringLiteral
    (String "'fn'"))
  (Whitespace " ")
  (Identifier "PACKAGES")
  (Eq "=")
  (ParenExpression
    (LParen "(")
    (StringLiteral
      (String "'numpy'"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'return x'"))"#
  );
}

/// Snowflake CREATE PROCEDURE with EXECUTE AS CALLER
#[test]
fn snowflake__create_procedure__execute_as_caller__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE PROCEDURE p(x FLOAT) RETURNS FLOAT LANGUAGE SQL EXECUTE AS CALLER AS 'BEGIN RETURN x; END'",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordFloat "FLOAT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordFloat "FLOAT"))
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "SQL")
  (Whitespace " ")
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "CALLER")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'BEGIN RETURN x; END'"))"#
  );
}

/// Snowflake CREATE PROCEDURE with RETURNS TABLE (col type)
#[test]
fn snowflake__create_procedure__returns_table__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE PROCEDURE p() RETURNS TABLE (col INT) LANGUAGE SQL AS 'BEGIN SELECT 1; END'",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "col")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "SQL")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'BEGIN SELECT 1; END'"))"#
  );
}

/// Snowflake CREATE PROCEDURE with CALLED ON NULL INPUT
#[test]
fn snowflake__create_procedure__called_on_null_input__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE PROCEDURE p(x INT) RETURNS INT CALLED ON NULL INPUT LANGUAGE SQL AS 'BEGIN RETURN x; END'",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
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
  (KeywordCalled "CALLED")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordNull "NULL")
  (Whitespace " ")
  (Identifier "INPUT")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "SQL")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'BEGIN RETURN x; END'"))"#
  );
}

/// Snowflake DROP PROCEDURE IF EXISTS p(arg_type): arg-type list is consumed cleanly
#[test]
fn snowflake__drop_procedure__if_exists__arg_type__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "DROP PROCEDURE IF EXISTS p(FLOAT)",
    r#"(DropProcedureStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "p")
  (LParen "(")
  (KeywordFloat "FLOAT")
  (RParen ")"))"#
  );
}
