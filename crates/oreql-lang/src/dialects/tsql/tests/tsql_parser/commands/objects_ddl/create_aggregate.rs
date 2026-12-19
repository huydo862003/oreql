use super::*;

#[test]
fn tsql__commands__create_clr_aggregate__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE AGGREGATE dbo.my_agg (@input NVARCHAR(200)) RETURNS NVARCHAR(MAX) EXTERNAL NAME MyAsm.MyAgg",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordAggregate "AGGREGATE")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "my_agg"))
  (Whitespace " ")
  (LParen "(")
  (PositionalParameter
    (Parameter "@input"))
  (DataType
    (Whitespace " ")
    (KeywordNvarchar "NVARCHAR")
    (DataTypeParameter
      (LParen "(")
      (NumberLiteral
        (Number "200"))
      (RParen ")")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordNvarchar "NVARCHAR")
    (DataTypeParameter
      (LParen "(")
      (Identifier "MAX")
      (RParen ")")))
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
  (Whitespace " ")
  (Identifier "NAME")
  (TableReference
    (Whitespace " ")
    (Identifier "MyAsm")
    (Dot ".")
    (Identifier "MyAgg")))"#
  );
}
