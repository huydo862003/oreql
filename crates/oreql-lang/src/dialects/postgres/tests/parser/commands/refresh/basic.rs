use super::*;

#[test]
fn postgres__refresh__materialized_view__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REFRESH MATERIALIZED VIEW mv_users",
    r#"(RefreshStatement
  (KeywordRefresh "REFRESH")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "mv_users"))"#
  );
}

#[test]
fn postgres__refresh_materialized_view__with_data__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REFRESH MATERIALIZED VIEW mv_users WITH DATA",
    r#"(RefreshStatement
  (KeywordRefresh "REFRESH")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "mv_users")
  (WithDataClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordData "DATA")))"#
  );
}

#[test]
fn postgres__refresh_materialized_view__concurrently__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REFRESH MATERIALIZED VIEW CONCURRENTLY mv_sales WITH NO DATA",
    r#"(RefreshStatement
  (KeywordRefresh "REFRESH")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (KeywordConcurrently "CONCURRENTLY")
  (Whitespace " ")
  (Identifier "mv_sales")
  (WithDataClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordNo "NO")
    (Whitespace " ")
    (KeywordData "DATA")))"#
  );
}
