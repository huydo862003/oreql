use super::*;

/// REINDEX without target rebuilds all indexes in all attached databases
#[test]
fn sqlite__reindex_statement__without_target__should_parse() {
  assert_tree!(
    SqliteDialect,
    "REINDEX",
    r#"(ReindexStatement
  (KeywordReindex "REINDEX"))"#
  );
}

/// REINDEX with table name rebuilds all indexes for that table
#[test]
fn sqlite__reindex_statement__with_table_name__should_parse() {
  assert_tree!(
    SqliteDialect,
    "REINDEX t",
    r#"(ReindexStatement
  (KeywordReindex "REINDEX")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}
