use super::*;

#[test]
fn base__refresh__with_materialized_view__should_parse() {
  assert_tree!(
    "REFRESH MATERIALIZED VIEW mv1",
    r#"(RefreshStatement
  (KeywordRefresh "REFRESH")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "mv1"))"#
  );
}
