use super::*;

#[test]
fn tsql__create_function__inline_table_valued__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE FUNCTION dbo.fn_inline (@id INT) RETURNS TABLE AS RETURN (SELECT id, name FROM dbo.t WHERE id = @id)",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (FunctionReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "fn_inline"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Parameter "@id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordTable "TABLE"))
  (Whitespace " ")
  (KeywordAs "AS")
  (ReturnStatement
    (Whitespace " ")
    (KeywordReturn "RETURN")
    (SubqueryExpression
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (ColumnReference
            (Whitespace " ")
            (Identifier "id"))
          (Comma ",")
          (ColumnReference
            (Whitespace " ")
            (Identifier "name")))
        (FromClause
          (Whitespace " ")
          (KeywordFrom "FROM")
          (TableExpression
            (TableReference
              (Whitespace " ")
              (Identifier "dbo")
              (Dot ".")
              (Identifier "t"))))
        (WhereClause
          (Whitespace " ")
          (KeywordWhere "WHERE")
          (BinaryExpression
            (Whitespace " ")
            (Identifier "id")
            (Operator
              (Whitespace " ")
              (Eq "="))
            (PositionalParameter
              (Whitespace " ")
              (Parameter "@id")))))
      (RParen ")"))))"#
  );
}
