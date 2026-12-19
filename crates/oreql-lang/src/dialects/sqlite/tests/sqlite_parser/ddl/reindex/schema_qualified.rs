use super::*;

/// REINDEX with schema-qualified name rebuilds indexes for a specific schema object
#[test]
fn sqlite__reindex_statement__with_schema_qualified_name__should_parse() {
  assert_tree!(
    SqliteDialect,
    "REINDEX main.t",
    r#"(ReindexStatement
  (KeywordReindex "REINDEX")
  (TableReference
    (Whitespace " ")
    (Identifier "main")
    (Dot ".")
    (Identifier "t")))"#
  );
}
