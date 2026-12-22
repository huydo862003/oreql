use super::*;

#[test]
fn hive__drop_view__basic__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"DROP VIEW v"#,
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v"))"#
  );
}

#[test]
fn hive__drop_view__if_exists__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"DROP VIEW IF EXISTS v"#,
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "v"))"#
  );
}
