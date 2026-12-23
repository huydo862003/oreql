use super::*;

#[test]
fn redshift__create_function__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE OR REPLACE FUNCTION add_em(INTEGER, INTEGER) RETURNS INTEGER STABLE AS $$ SELECT $1 + $2 $$ LANGUAGE sql",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "add_em")
  (LParen "(")
  (ColumnDefinition
    (KeywordInteger "INTEGER")
    (DataType))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (KeywordInteger "INTEGER")
    (DataType))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordInteger "INTEGER"))
  (Whitespace " ")
  (KeywordStable "STABLE")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ SELECT $1 + $2 $$")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "sql"))"#
  );
}

#[test]
fn redshift__create_function__immutable__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE FUNCTION add_em(INTEGER, INTEGER) RETURNS INTEGER IMMUTABLE AS $$ SELECT $1 + $2 $$ LANGUAGE sql",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "add_em")
  (LParen "(")
  (ColumnDefinition
    (KeywordInteger "INTEGER")
    (DataType))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (KeywordInteger "INTEGER")
    (DataType))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordInteger "INTEGER"))
  (Whitespace " ")
  (KeywordImmutable "IMMUTABLE")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ SELECT $1 + $2 $$")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "sql"))"#
  );
}

#[test]
fn redshift__create_function__volatile__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE FUNCTION add_em(INTEGER, INTEGER) RETURNS INTEGER VOLATILE AS $$ SELECT $1 + $2 $$ LANGUAGE sql",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "add_em")
  (LParen "(")
  (ColumnDefinition
    (KeywordInteger "INTEGER")
    (DataType))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (KeywordInteger "INTEGER")
    (DataType))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordInteger "INTEGER"))
  (Whitespace " ")
  (KeywordVolatile "VOLATILE")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ SELECT $1 + $2 $$")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "sql"))"#
  );
}

#[test]
fn redshift__create_function__returns_null_on_null_input__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE FUNCTION f(VARCHAR) RETURNS VARCHAR STABLE RETURNS NULL ON NULL INPUT AS $$ SELECT $1 $$ LANGUAGE sql",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (ColumnDefinition
    (KeywordVarchar "VARCHAR")
    (DataType))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordVarchar "VARCHAR"))
  (Whitespace " ")
  (KeywordStable "STABLE")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (Whitespace " ")
  (KeywordNull "NULL")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordNull "NULL")
  (Whitespace " ")
  (KeywordInput "INPUT")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ SELECT $1 $$")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "sql"))"#
  );
}

#[test]
fn redshift__create_function__called_on_null_input__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE FUNCTION f(VARCHAR) RETURNS VARCHAR STABLE CALLED ON NULL INPUT AS $$ SELECT $1 $$ LANGUAGE sql",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (ColumnDefinition
    (KeywordVarchar "VARCHAR")
    (DataType))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordVarchar "VARCHAR"))
  (Whitespace " ")
  (KeywordStable "STABLE")
  (Whitespace " ")
  (KeywordCalled "CALLED")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordNull "NULL")
  (Whitespace " ")
  (KeywordInput "INPUT")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ SELECT $1 $$")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "sql"))"#
  );
}

#[test]
fn redshift__create_function__security_definer__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE FUNCTION f(INTEGER) RETURNS INTEGER STABLE SECURITY DEFINER AS $$ SELECT $1 $$ LANGUAGE sql",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (ColumnDefinition
    (KeywordInteger "INTEGER")
    (DataType))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordInteger "INTEGER"))
  (Whitespace " ")
  (KeywordStable "STABLE")
  (Whitespace " ")
  (KeywordSecurity "SECURITY")
  (Whitespace " ")
  (KeywordDefiner "DEFINER")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ SELECT $1 $$")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "sql"))"#
  );
}

#[test]
fn redshift__create_function__python__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE FUNCTION f(VARCHAR) RETURNS VARCHAR IMMUTABLE AS $$ return args[0].upper() $$ LANGUAGE plpythonu",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (ColumnDefinition
    (KeywordVarchar "VARCHAR")
    (DataType))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordVarchar "VARCHAR"))
  (Whitespace " ")
  (KeywordImmutable "IMMUTABLE")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ return args[0].upper() $$")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "plpythonu"))"#
  );
}
