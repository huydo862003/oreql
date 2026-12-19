use super::*;

#[test]
fn sqlite__alter_index__rename__should_parse() {
  assert_tree!(
    SqliteDialect,
    "ALTER INDEX myidx RENAME TO newidx",
    r#"(AlterIndexStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (TableReference
    (Whitespace " ")
    (Identifier "myidx"))
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (TableReference
    (Whitespace " ")
    (Identifier "newidx")))"#
  );
}
