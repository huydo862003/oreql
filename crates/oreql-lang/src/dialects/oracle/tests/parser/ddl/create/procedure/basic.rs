use super::*;

/// Oracle CREATE OR REPLACE PROCEDURE basic (CreateProcedureStatement with BeginStatement)
#[test]
fn oracle__create_procedure__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE OR REPLACE PROCEDURE p(x IN NUMBER) AS BEGIN NULL; END",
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
    (Whitespace " ")
    (KeywordIn "IN")
    (DataType
      (Whitespace " ")
      (KeywordNumber "NUMBER")))
  (RParen ")")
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

/// Oracle CREATE OR REPLACE EDITIONABLE PROCEDURE with AUTHID DEFINER
#[test]
fn oracle__create_procedure__editionable_authid__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE OR REPLACE EDITIONABLE PROCEDURE p(x IN NUMBER) AUTHID DEFINER AS BEGIN NULL; END",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordEditionable "EDITIONABLE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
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
  (Identifier "AUTHID")
  (Whitespace " ")
  (Identifier "DEFINER")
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
