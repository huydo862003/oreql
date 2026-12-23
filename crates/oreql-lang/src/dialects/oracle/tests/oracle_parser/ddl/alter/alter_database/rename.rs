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
  (Whitespace " ")
  (Identifier "db")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "db2")))"#
  );
}
