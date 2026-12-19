use super::*;

/// REINDEX without target
#[test]
fn postgres__reindex__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REINDEX",
    r#"(ReindexStatement
  (KeywordReindex "REINDEX"))"#
  );
}

/// REINDEX with a table name
#[test]
fn postgres__reindex__table_name__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REINDEX t",
    r#"(ReindexStatement
  (KeywordReindex "REINDEX")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}
