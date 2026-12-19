use super::*;

#[test]
fn tsql__alter_database__set_recovery__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER DATABASE app_db SET RECOVERY SIMPLE",
    r#"(AlterDatabaseStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "app_db")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "RECOVERY")
  (Whitespace " ")
  (Identifier "SIMPLE"))"#
  );
}
