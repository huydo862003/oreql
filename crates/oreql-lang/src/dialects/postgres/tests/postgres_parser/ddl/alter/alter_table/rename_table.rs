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
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (TableReference
    (Whitespace " ")
    (Identifier "new_name")))"#
  );
}
