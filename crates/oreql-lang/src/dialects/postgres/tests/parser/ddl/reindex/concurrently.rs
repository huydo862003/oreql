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
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn postgres__reindex__concurrently_table__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REINDEX SCHEMA CONCURRENTLY myschema",
    r#"(ReindexStatement
  (KeywordReindex "REINDEX")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (KeywordConcurrently "CONCURRENTLY")
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}

#[test]
fn postgres__reindex__concurrently_index__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REINDEX INDEX CONCURRENTLY idx",
    r#"(ReindexStatement
  (KeywordReindex "REINDEX")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (KeywordConcurrently "CONCURRENTLY")
  (Whitespace " ")
  (Identifier "idx"))"#
  );
}
