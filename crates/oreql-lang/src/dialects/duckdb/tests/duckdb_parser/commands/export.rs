use super::*;

#[test]
fn duckdb__export_database__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "EXPORT DATABASE 'path'",
    r#"(ExportDatabaseStatement
  (KeywordExport "EXPORT")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (StringLiteral
    (Whitespace " ")
    (String "'path'")))"#
  );
}
