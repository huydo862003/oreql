use super::*;

/// CREATE PROCEDURE with body
#[test]
fn postgres__create_procedure__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE PROCEDURE myproc() LANGUAGE SQL BEGIN ATOMIC SELECT 1; END",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "myproc")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "SQL")
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (Identifier "ATOMIC")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Number "1")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

#[test]
fn postgres__create_procedure__with_params__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE PROCEDURE p(x INTEGER, y TEXT) LANGUAGE SQL AS $$ INSERT INTO t VALUES (x, y) $$",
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
      (KeywordInteger "INTEGER")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "y")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "SQL")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ INSERT INTO t VALUES (x, y) $$"))"#
  );
}

#[test]
fn postgres__create_procedure__or_replace__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE OR REPLACE PROCEDURE p() LANGUAGE plpgsql AS $$ BEGIN NULL; END $$",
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
  (RParen ")")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "plpgsql")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (HeredocString "$$ BEGIN NULL; END $$"))"#
  );
}
