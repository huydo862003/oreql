use super::*;

/// ALTER VIEW RENAME TO renames a view
#[test]
fn mysql__alter_view__rename() {
  assert_tree!(
    MysqlDialect,
    "ALTER VIEW v RENAME TO v2",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (TableReference
    (Whitespace " ")
    (Identifier "v"))
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (TableReference
    (Whitespace " ")
    (Identifier "v2")))"#
  );
}
