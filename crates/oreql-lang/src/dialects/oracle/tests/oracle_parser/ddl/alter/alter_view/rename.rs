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
