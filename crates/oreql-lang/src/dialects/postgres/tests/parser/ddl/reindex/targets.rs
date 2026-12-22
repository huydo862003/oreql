use super::*;

/// REINDEX INDEX with object type keyword
#[test]
fn postgres__reindex__index__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REINDEX INDEX idx_name",
    r#"(ReindexStatement
  (KeywordReindex "REINDEX")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx_name"))"#
  );
}
