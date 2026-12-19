use super::*;

/// ANALYZE with schema-qualified name targets a table in a named schema
#[test]
fn sqlite__analyze_statement__with_schema_qualified_name__should_parse() {
  assert_tree!(
    SqliteDialect,
    "ANALYZE main.t",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (TableReference
    (Whitespace " ")
    (Identifier "main")
    (Dot ".")
    (Identifier "t")))"#
  );
}
