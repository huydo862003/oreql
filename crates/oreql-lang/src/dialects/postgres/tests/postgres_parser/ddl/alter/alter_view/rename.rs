use super::*;

#[test]
fn postgres__alter_view__rename__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER VIEW myview RENAME TO newview",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "myview")
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "newview"))"#
  );
}

#[test]
fn postgres__alter_materialized_view__rename__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER MATERIALIZED VIEW myview RENAME TO newview",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "myview")
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "newview"))"#
  );
}
