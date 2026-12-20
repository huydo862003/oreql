use super::*;

#[test]
fn tsql__alter_schema__transfer__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER SCHEMA sales TRANSFER dbo.t",
    r#"(AlterSchemaStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "sales")
  (Whitespace " ")
  (KeywordTransfer "TRANSFER")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t")))"#
  );
}
