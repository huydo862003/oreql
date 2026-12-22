use super::*;

#[test]
fn tsql__drop_database__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DROP DATABASE mydb",
    r#"(DropDatabaseStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}
