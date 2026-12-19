use super::*;

#[test]
fn oracle__create_procedure__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE OR REPLACE PROCEDURE p1 (x IN NUMBER) AS BEGIN NULL; END;",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (FunctionReference
    (Whitespace " ")
    (Identifier "p1"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (Whitespace " ")
    (KeywordIn "IN")
    (DataType
      (Whitespace " ")
      (KeywordDecimal "NUMBER")))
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
    (KeywordEnd "END"))
  (Semicolon ";"))"#
  );
}
