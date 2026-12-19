use super::*;

#[test]
fn oracle__alter_database__rename__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER DATABASE db RENAME TO db2",
    r#"(AlterDatabaseStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (DatabaseReference
    (Whitespace " ")
    (Identifier "db"))
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (TableReference
    (Whitespace " ")
    (Identifier "db2")))"#
  );
}
