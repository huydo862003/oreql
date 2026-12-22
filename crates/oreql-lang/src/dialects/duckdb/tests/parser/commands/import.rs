use super::*;

#[test]
fn duckdb__import_database__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "IMPORT DATABASE 'path'",
    r#"(ImportDatabaseStatement
  (KeywordImport "IMPORT")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (StringLiteral
    (Whitespace " ")
    (String "'path'")))"#
  );
}
