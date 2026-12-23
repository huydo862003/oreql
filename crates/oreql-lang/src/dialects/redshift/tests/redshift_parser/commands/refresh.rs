use super::*;

#[test]
fn redshift__refresh__materialized_view__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "REFRESH MATERIALIZED VIEW mv",
    r#"(RefreshStatement
  (KeywordRefresh "REFRESH")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "mv"))"#
  );
}
