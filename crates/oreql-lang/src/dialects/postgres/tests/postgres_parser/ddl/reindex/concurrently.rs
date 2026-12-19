use super::*;

/// REINDEX TABLE CONCURRENTLY
#[test]
fn postgres__reindex__concurrently__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REINDEX TABLE CONCURRENTLY t",
    r#"(ReindexStatement
  (KeywordReindex "REINDEX")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (KeywordConcurrently "CONCURRENTLY")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}
