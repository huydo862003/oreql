use super::*;

#[test]
fn tsql__update__output_from__should_parse() {
  assert_tree!(
    TsqlDialect,
    "UPDATE t SET a = 1 OUTPUT INSERTED.a FROM t",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (OutputClause
    (Whitespace " ")
    (KeywordOutput "OUTPUT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "INSERTED")
      (Dot ".")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}
