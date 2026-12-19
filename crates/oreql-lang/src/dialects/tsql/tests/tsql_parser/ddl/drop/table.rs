use super::*;

#[test]
fn tsql__drop_table__if_exists__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DROP TABLE IF EXISTS dbo.t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t")))"#
  );
}
