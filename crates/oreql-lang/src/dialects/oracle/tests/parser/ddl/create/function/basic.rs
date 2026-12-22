use super::*;

/// Oracle CREATE OR REPLACE FUNCTION with RETURN and IS/BEGIN block
#[test]
fn oracle__create_function__return_is_begin__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE OR REPLACE FUNCTION f RETURN NUMBER IS BEGIN RETURN 1; END;",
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
  (Whitespace " ")
  (KeywordReturn "RETURN")
  (DataType
    (Whitespace " ")
    (KeywordNumber "NUMBER"))
  (Whitespace " ")
  (KeywordIs "IS")
  (BeginStatement
    (Whitespace " ")
    (KeywordBegin "BEGIN")
    (ReturnStatement
      (Whitespace " ")
      (KeywordReturn "RETURN")
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))
    (Semicolon ";")
    (Whitespace " ")
    (KeywordEnd "END"))
  (Semicolon ";"))"#
  );
}

/// Oracle CREATE OR REPLACE EDITIONABLE FUNCTION with RETURN type, DETERMINISTIC, AUTHID
#[test]
fn oracle__create_function__editionable_authid__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE OR REPLACE EDITIONABLE FUNCTION f(x IN NUMBER) RETURN NUMBER DETERMINISTIC AUTHID CURRENT_USER AS BEGIN NULL; END",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordEditionable "EDITIONABLE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (Whitespace " ")
    (KeywordIn "IN")
    (DataType
      (Whitespace " ")
      (KeywordNumber "NUMBER")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturn "RETURN")
  (DataType
    (Whitespace " ")
    (KeywordNumber "NUMBER"))
  (Whitespace " ")
  (Identifier "DETERMINISTIC")
  (Whitespace " ")
  (Identifier "AUTHID")
  (Whitespace " ")
  (KeywordCurrentUser "CURRENT_USER")
  (Whitespace " ")
  (KeywordAs "AS")
  (BeginStatement
    (Whitespace " ")
    (KeywordBegin "BEGIN")
    (Whitespace " ")
    (KeywordNull "NULL")
    (Semicolon ";")
    (Whitespace " ")
    (KeywordEnd "END")))"#
  );
}

/// Oracle `CREATE FUNCTION f RETURN type AS LANGUAGE C LIBRARY lib NAME 'c_func'`
#[test]
fn oracle__create_function__language_c__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE FUNCTION f RETURN NUMBER AS LANGUAGE C LIBRARY mylib NAME 'c_func'",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (Whitespace " ")
  (KeywordReturn "RETURN")
  (DataType
    (Whitespace " ")
    (KeywordNumber "NUMBER"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "C")
  (Whitespace " ")
  (Identifier "LIBRARY")
  (Whitespace " ")
  (Identifier "mylib")
  (Whitespace " ")
  (Identifier "NAME")
  (Whitespace " ")
  (String "'c_func'"))"#
  );
}

/// Oracle `CREATE FUNCTION f RETURN type PIPELINED IS ...` pipelined table function
#[test]
fn oracle__create_function__pipelined__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE FUNCTION f RETURN t_tbl PIPELINED IS BEGIN PIPE ROW(1); RETURN; END",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (Whitespace " ")
  (KeywordReturn "RETURN")
  (DataType
    (Whitespace " ")
    (Identifier "t_tbl"))
  (Whitespace " ")
  (Identifier "PIPELINED")
  (Whitespace " ")
  (KeywordIs "IS")
  (BeginStatement
    (Whitespace " ")
    (KeywordBegin "BEGIN")
    (PipeRowStatement
      (Whitespace " ")
      (KeywordPipe "PIPE")
      (Whitespace " ")
      (KeywordRow "ROW")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")"))
    (Semicolon ";")
    (ReturnStatement
      (Whitespace " ")
      (KeywordReturn "RETURN"))
    (Semicolon ";")
    (Whitespace " ")
    (KeywordEnd "END")))"#
  );
}
