use super::*;

#[test]
fn tsql__create_procedure__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE PROCEDURE dbo.usp_test @id INT AS BEGIN SELECT @id END",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "usp_test"))
  (ColumnDefinition
    (Whitespace " ")
    (Parameter "@id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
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
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
