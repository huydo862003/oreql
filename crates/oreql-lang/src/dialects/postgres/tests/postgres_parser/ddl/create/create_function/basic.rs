use super::*;

/// CREATE FUNCTION with RETURNS and BEGIN/END body
#[test]
fn postgres__create_function__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE FUNCTION f() RETURNS INT BEGIN RETURN 1; END",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (Identifier "RETURN")
  (Whitespace " ")
  (Number "1")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

/// CREATE PROCEDURE with dollar-quoted body
#[test]
fn postgres__create_function__procedure__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE PROCEDURE p() LANGUAGE sql AS $$ SELECT 1 $$",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "sql")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ SELECT 1 $$"))"#
  );
}

#[test]
fn postgres__create_function__returns_table__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE FUNCTION get_data(x INT) RETURNS TABLE (id INT, name TEXT) LANGUAGE sql AS $$ SELECT id, name FROM t WHERE t.x = x $$",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "get_data")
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
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "sql")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ SELECT id, name FROM t WHERE t.x = x $$"))"#
  );
}

#[test]
fn postgres__create_function__returns_setof__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE FUNCTION get_all() RETURNS SETOF t LANGUAGE sql AS $$ SELECT * FROM t $$",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "get_all")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (Whitespace " ")
  (Identifier "SETOF")
  (DataType
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "sql")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ SELECT * FROM t $$"))"#
  );
}

#[test]
fn postgres__create_function__called_on_null_input__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE FUNCTION f(x INT) RETURNS INT CALLED ON NULL INPUT LANGUAGE sql AS $$ SELECT x $$",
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
  (KeywordInput "INPUT")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "sql")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ SELECT x $$"))"#
  );
}

#[test]
fn postgres__create_function__returns_null_on_null_input__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE FUNCTION f(x INT) RETURNS INT RETURNS NULL ON NULL INPUT LANGUAGE sql AS $$ SELECT x $$",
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
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "sql")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ SELECT x $$"))"#
  );
}

#[test]
fn postgres__create_function__security_definer__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE FUNCTION f() RETURNS VOID SECURITY DEFINER LANGUAGE plpgsql AS $$ BEGIN END $$",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (Identifier "VOID"))
  (Whitespace " ")
  (KeywordSecurity "SECURITY")
  (Whitespace " ")
  (Identifier "DEFINER")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "plpgsql")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ BEGIN END $$"))"#
  );
}

#[test]
fn postgres__create_function__with_cost__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE FUNCTION f(x INT) RETURNS INT COST 100 LANGUAGE sql AS $$ SELECT x $$",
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
  (KeywordCost "COST")
  (NumberLiteral
    (Whitespace " ")
    (Number "100"))
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "sql")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ SELECT x $$"))"#
  );
}
