use super::*;

#[test]
fn tsql__drop_view__if_exists__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DROP VIEW IF EXISTS dbo.v",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "v")))"#
  );
}
