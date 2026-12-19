use super::*;

#[test]
fn tsql__create_procedure__output_param__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE PROCEDURE dbo.p @in INT, @out INT OUTPUT AS BEGIN SET @out = @in END",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (FunctionReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "p"))
  (ColumnDefinition
    (Whitespace " ")
    (Parameter "@in")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Parameter "@out")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (Whitespace " ")
    (KeywordOutput "OUTPUT"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (SetStatement
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (Parameter "@out")
    (Whitespace " ")
    (Eq "=")
    (PositionalParameter
      (Whitespace " ")
      (Parameter "@in")))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
