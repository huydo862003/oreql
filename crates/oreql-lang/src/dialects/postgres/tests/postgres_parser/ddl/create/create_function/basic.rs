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
  (FunctionReference
    (Whitespace " ")
    (Identifier "f"))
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
  (FunctionReference
    (Whitespace " ")
    (Identifier "p"))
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
