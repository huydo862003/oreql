use super::*;

#[test]
fn postgres__drop_materialized_view__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP MATERIALIZED VIEW mv",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "mv"))"#
  );
}
