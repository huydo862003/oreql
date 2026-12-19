use super::*;

/// ALTER INDEX RENAME TO for renaming an index
#[test]
fn mysql__alter_index__rename() {
  assert_tree!(
    MysqlDialect,
    "ALTER INDEX idx RENAME TO newidx",
    r#"(AlterIndexStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (TableReference
    (Whitespace " ")
    (Identifier "idx"))
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (TableReference
    (Whitespace " ")
    (Identifier "newidx")))"#
  );
}
