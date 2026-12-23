use super::*;

#[test]
fn sqlite__alter_view__rename__should_parse() {
  assert_tree!(
    SqliteDialect,
    "ALTER VIEW myview RENAME TO newview",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "myview")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "newview")))"#
  );
}
