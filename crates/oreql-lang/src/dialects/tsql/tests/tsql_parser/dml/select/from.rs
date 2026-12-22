use super::*;

#[test]
fn tsql__select__from__schema_qualified__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT id FROM dbo.users",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "dbo")
        (Dot ".")
        (Identifier "users")))))"#
  );
}
