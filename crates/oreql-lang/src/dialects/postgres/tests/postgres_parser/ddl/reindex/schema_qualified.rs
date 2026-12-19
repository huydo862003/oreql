use super::*;

/// REINDEX INDEX with schema-qualified name
#[test]
fn postgres__reindex__schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "REINDEX INDEX myschema.idx_name",
    r#"(ReindexStatement
  (KeywordReindex "REINDEX")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (TableReference
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "idx_name")))"#
  );
}
