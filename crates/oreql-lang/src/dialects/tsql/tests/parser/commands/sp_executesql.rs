use super::*;

#[test]
fn tsql__commands__sp_executesql__should_parse() {
  assert_tree!(
    TsqlDialect,
    "EXEC sp_executesql N'SELECT @x', N'@x INT', @x = 42",
    r#"(ExecStatement
  (KeywordExec "EXEC")
  (Whitespace " ")
  (Identifier "sp_executesql")
  (StringLiteral
    (Whitespace " ")
    (NationalString "N'SELECT @x'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (NationalString "N'@x INT'"))
  (Comma ",")
  (BinaryExpression
    (PositionalParameter
      (Whitespace " ")
      (Parameter "@x"))
    (Operator
      (Whitespace " ")
      (Eq "="))
    (NumberLiteral
      (Whitespace " ")
      (Number "42"))))"#
  );
}
