use super::*;

/// Snowflake `CREATE OR REPLACE FUNCTION f(x FLOAT) RETURNS FLOAT LANGUAGE SQL AS 'x * 2'`
#[test]
fn snowflake__ddl__create_function__or_replace_float_sql__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE OR REPLACE FUNCTION f(x FLOAT) RETURNS FLOAT LANGUAGE SQL AS 'x * 2'",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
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
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'x * 2'"))"#
  );
}

/// Snowflake CREATE FUNCTION f(x INT) RETURNS INT LANGUAGE JAVASCRIPT AS '...'
#[test]
fn snowflake__create_function__javascript__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE FUNCTION f(x INT) RETURNS INT LANGUAGE JAVASCRIPT AS $$return x;$$",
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
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "JAVASCRIPT")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$return x;$$"))"#
  );
}

/// Snowflake CREATE FUNCTION f(x INT DEFAULT 0) RETURNS INT LANGUAGE SQL AS '...'
#[test]
fn snowflake__create_function__default_arg__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE FUNCTION f(x INT DEFAULT 0) RETURNS INT LANGUAGE SQL AS 'SELECT x'",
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
      (KeywordInt "INT"))
    (Whitespace " ")
    (KeywordDefault "DEFAULT")
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "SQL")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'SELECT x'"))"#
  );
}

/// Snowflake CREATE FUNCTION f(...) RETURNS TABLE (col INT) LANGUAGE SQL AS '...'
#[test]
fn snowflake__create_function__returns_table__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE FUNCTION f(x INT) RETURNS TABLE (val INT) LANGUAGE SQL AS 'SELECT x'",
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
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "val")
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
  (String "'SELECT x'"))"#
  );
}

/// Snowflake CREATE FUNCTION f(...) RETURNS INT CALLED ON NULL INPUT LANGUAGE SQL AS '...'
#[test]
fn snowflake__create_function__called_on_null_input__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE FUNCTION f(x INT) RETURNS INT CALLED ON NULL INPUT LANGUAGE SQL AS 'SELECT x'",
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
  (String "'SELECT x'"))"#
  );
}

/// Snowflake CREATE FUNCTION f(...) RETURNS NULL ON NULL INPUT LANGUAGE SQL AS '...'
#[test]
fn snowflake__create_function__returns_null_on_null_input__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE FUNCTION f(x INT) RETURNS NULL ON NULL INPUT LANGUAGE SQL AS 'SELECT x'",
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
  (Whitespace " ")
  (KeywordNull "NULL")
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
  (String "'SELECT x'"))"#
  );
}

/// Snowflake CREATE FUNCTION f(...) VOLATILE LANGUAGE SQL AS '...'
#[test]
fn snowflake__create_function__volatile__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE FUNCTION f(x INT) RETURNS INT VOLATILE LANGUAGE SQL AS 'SELECT x'",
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
  (KeywordVolatile "VOLATILE")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "SQL")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'SELECT x'"))"#
  );
}

/// Snowflake CREATE FUNCTION f(...) MEMOIZABLE LANGUAGE SQL AS '...'
#[test]
fn snowflake__create_function__memoizable__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE FUNCTION f(x INT) RETURNS INT MEMOIZABLE LANGUAGE SQL AS 'SELECT x'",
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
  (Identifier "MEMOIZABLE")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "SQL")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'SELECT x'"))"#
  );
}

/// Snowflake CREATE FUNCTION with LANGUAGE PYTHON + RUNTIME_VERSION + HANDLER + PACKAGES
#[test]
fn snowflake__create_function__python__runtime_handler_packages__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE FUNCTION f(x FLOAT) RETURNS FLOAT LANGUAGE PYTHON RUNTIME_VERSION='3.11' HANDLER='fn' PACKAGES=('numpy') AS 'return x'",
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

/// Snowflake CREATE FUNCTION with LANGUAGE JAVA + RUNTIME_VERSION + HANDLER + IMPORTS
#[test]
fn snowflake__create_function__java__runtime_handler_imports__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE FUNCTION f(x INT) RETURNS INT LANGUAGE JAVA RUNTIME_VERSION='11' HANDLER='path.method' IMPORTS=('@stage/file.jar') AS 'return x'",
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
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "JAVA")
  (Whitespace " ")
  (Identifier "RUNTIME_VERSION")
  (Eq "=")
  (StringLiteral
    (String "'11'"))
  (Whitespace " ")
  (Identifier "HANDLER")
  (Eq "=")
  (StringLiteral
    (String "'path.method'"))
  (Whitespace " ")
  (Identifier "IMPORTS")
  (Eq "=")
  (ParenExpression
    (LParen "(")
    (StringLiteral
      (String "'@stage/file.jar'"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'return x'"))"#
  );
}

/// Snowflake CREATE SECURE FUNCTION with COMMENT and COPY GRANTS
#[test]
fn snowflake__create_function__secure_comment_copy_grants__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE SECURE FUNCTION f(x INT) RETURNS INT COMMENT='text' COPY GRANTS LANGUAGE SQL AS 'SELECT x'",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSecure "SECURE")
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
  (KeywordComment "COMMENT")
  (Eq "=")
  (StringLiteral
    (String "'text'"))
  (Whitespace " ")
  (KeywordCopy "COPY")
  (Whitespace " ")
  (KeywordGrants "GRANTS")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "SQL")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'SELECT x'"))"#
  );
}

/// Snowflake CREATE FUNCTION with EXTERNAL_ACCESS_INTEGRATIONS and SECRETS
#[test]
fn snowflake__create_function__external_access_integrations__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE FUNCTION f(x INT) RETURNS INT LANGUAGE PYTHON RUNTIME_VERSION='3.11' EXTERNAL_ACCESS_INTEGRATIONS=(i1) SECRETS=('key'=s1) HANDLER='fn' AS 'return x'",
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
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "PYTHON")
  (Whitespace " ")
  (Identifier "RUNTIME_VERSION")
  (Eq "=")
  (StringLiteral
    (String "'3.11'"))
  (Whitespace " ")
  (Identifier "EXTERNAL_ACCESS_INTEGRATIONS")
  (Eq "=")
  (ParenExpression
    (LParen "(")
    (Identifier "i1")
    (RParen ")"))
  (Whitespace " ")
  (Identifier "SECRETS")
  (Eq "=")
  (ParenExpression
    (LParen "(")
    (BinaryExpression
      (StringLiteral
        (String "'key'"))
      (Operator
        (Eq "="))
      (Identifier "s1"))
    (RParen ")"))
  (Whitespace " ")
  (Identifier "HANDLER")
  (Eq "=")
  (StringLiteral
    (String "'fn'"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'return x'"))"#
  );
}

/// Snowflake CREATE AGGREGATE FUNCTION f(...) RETURNS type LANGUAGE ... AS '...'
#[test]
fn snowflake__create_aggregate_function__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE AGGREGATE FUNCTION f(x FLOAT) RETURNS FLOAT LANGUAGE PYTHON RUNTIME_VERSION='3.11' HANDLER='fn' AS 'return x'",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordAggregate "AGGREGATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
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
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'return x'"))"#
  );
}

/// Snowflake DROP FUNCTION IF EXISTS f(arg_type): arg-type list is consumed cleanly
#[test]
fn snowflake__drop_function__if_exists__arg_type__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "DROP FUNCTION IF EXISTS f(FLOAT)",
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
  (Identifier "f")
  (LParen "(")
  (KeywordFloat "FLOAT")
  (RParen ")"))"#
  );
}

/// Snowflake CREATE OR ALTER FUNCTION f(...) RETURNS INT LANGUAGE SQL AS '...'
#[test]
fn snowflake__create_or_alter_function__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE OR ALTER FUNCTION f(x INT) RETURNS INT LANGUAGE SQL AS 'SELECT x'",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordAlter "ALTER")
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
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "SQL")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'SELECT x'"))"#
  );
}
