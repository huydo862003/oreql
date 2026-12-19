use super::*;

#[test]
fn postgres__refresh_materialized_view__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REFRESH MATERIALIZED VIEW mv_users",
    r#"(RefreshStatement
  (KeywordRefresh "REFRESH")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (TableReference
    (Whitespace " ")
    (Identifier "mv_users")))"#
  );
}
