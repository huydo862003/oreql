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
  (SchemaReference
    (Whitespace " ")
    (Identifier "sales"))
  (Whitespace " ")
  (KeywordTransfer "TRANSFER")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t")))"#
  );
}
