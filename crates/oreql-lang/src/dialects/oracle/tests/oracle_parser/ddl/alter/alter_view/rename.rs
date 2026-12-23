use super::*;

#[test]
fn oracle__alter_view__rename__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER VIEW v RENAME TO v2",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "v2")))"#
  );
}
