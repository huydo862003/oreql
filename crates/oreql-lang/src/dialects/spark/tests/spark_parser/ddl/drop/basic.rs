use super::*;

#[test]
fn spark__ddl__drop__basic__drop_table__should_parse() {
  assert_tree!(
    SparkDialect,
    "DROP TABLE t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn spark__ddl__drop__basic__drop_view__should_parse() {
  assert_tree!(
    SparkDialect,
    "DROP VIEW v",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v"))"#
  );
}
