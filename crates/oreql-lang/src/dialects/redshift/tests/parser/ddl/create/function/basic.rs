use super::*;

/// Redshift CREATE FUNCTION sql UDF
#[test]
fn redshift__create_function__sql_udf__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE FUNCTION f(x INT) RETURNS INT STABLE AS $$ SELECT x $$ LANGUAGE sql",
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
  (KeywordStable "STABLE")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ SELECT x $$")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "sql"))"#
  );
}

/// Redshift CREATE OR REPLACE FUNCTION
#[test]
fn redshift__create_function__or_replace__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE OR REPLACE FUNCTION f(x INT) RETURNS INT VOLATILE AS $$ SELECT x $$ LANGUAGE sql",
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
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ SELECT x $$")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "sql"))"#
  );
}

/// Redshift DROP FUNCTION IF EXISTS f(arg_type)
#[test]
fn redshift__drop_function__if_exists__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP FUNCTION IF EXISTS f(INT)",
    r#"(DropFunctionWithParamsStatement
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
  (KeywordInt "INT")
  (RParen ")"))"#
  );
}

/// Redshift CREATE EXTERNAL FUNCTION Lambda UDF
#[test]
fn redshift__create_external_function__lambda__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE EXTERNAL FUNCTION f(VARCHAR) RETURNS VARCHAR VOLATILE LAMBDA 'my_fn' IAM_ROLE 'arn:aws:iam::123:role/myrole'",
    r#"(CreateExternalFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (KeywordVarchar "VARCHAR")
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (Whitespace " ")
  (KeywordVarchar "VARCHAR")
  (Whitespace " ")
  (KeywordVolatile "VOLATILE")
  (Whitespace " ")
  (Identifier "LAMBDA")
  (Whitespace " ")
  (String "'my_fn'")
  (Whitespace " ")
  (Identifier "IAM_ROLE")
  (Whitespace " ")
  (String "'arn:aws:iam::123:role/myrole'"))"#
  );
}
