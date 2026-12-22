use super::*;

/// T-SQL CREATE FUNCTION scalar form
#[test]
fn tsql__create_function__scalar__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE FUNCTION f(@x INT) RETURNS INT AS BEGIN RETURN @x + 1 END",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (ColumnDefinition
    (Parameter "@x")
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
        (Parameter "@x"))
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

/// T-SQL CREATE FUNCTION inline table-valued
#[test]
fn tsql__create_function__inline_tvf__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE FUNCTION f(@x INT) RETURNS TABLE AS RETURN (SELECT @x AS col)",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (ColumnDefinition
    (Parameter "@x")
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
          (SelectExpressionList
            (AliasExpression
              (PositionalParameter
                (Whitespace " ")
                (Parameter "@x"))
              (Whitespace " ")
              (KeywordAs "AS")
              (Whitespace " ")
              (Identifier "col")))))
      (RParen ")"))))"#
  );
}
