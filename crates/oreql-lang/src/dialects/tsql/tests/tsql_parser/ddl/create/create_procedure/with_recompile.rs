use super::*;

#[test]
fn tsql__create_procedure__with_recompile_and_default_null__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE PROCEDURE dbo.p_t @id INT = NULL WITH RECOMPILE AS BEGIN SELECT @id; END",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "p_t"))
  (ColumnDefinition
    (Whitespace " ")
    (Parameter "@id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (Whitespace " ")
    (Eq "=")
    (NullLiteral
      (Whitespace " ")
      (KeywordNull "NULL")))
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (Identifier "RECOMPILE")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (PositionalParameter
          (Whitespace " ")
          (Parameter "@id")))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
