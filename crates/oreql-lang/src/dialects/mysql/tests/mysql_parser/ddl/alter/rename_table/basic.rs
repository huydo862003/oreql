use super::*;

#[test]
fn mysql__rename_table__basic__should_parse() {
  assert_tree!(
    MysqlDialect,
    "RENAME TABLE old_t TO new_t",
    r#"(RenameTableStatement
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "old_t")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "new_t"))"#
  );
}
