use super::*;

/// ALTER INDEX RENAME TO for renaming an index
#[test]
fn mysql__alter_index__rename__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER INDEX idx RENAME TO newidx",
    r#"(AlterIndexStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "newidx")))"#
  );
}
