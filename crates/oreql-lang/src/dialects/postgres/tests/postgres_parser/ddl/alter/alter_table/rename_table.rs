use super::*;

/// ALTER TABLE RENAME TO
#[test]
fn postgres__alter_table__rename_table__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t RENAME TO new_name",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_name")))"#
  );
}
