use super::*;

#[test]
fn tsql__create_function__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE FUNCTION dbo.fn_add (@a INT, @b INT) RETURNS INT AS BEGIN RETURN @a + @b END",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (FunctionReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "fn_add"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Parameter "@a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Parameter "@b")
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
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (ReturnStatement
    (Whitespace " ")
    (KeywordReturn "RETURN")
    (BinaryExpression
      (PositionalParameter
        (Whitespace " ")
        (Parameter "@a"))
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (PositionalParameter
        (Whitespace " ")
        (Parameter "@b"))))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
