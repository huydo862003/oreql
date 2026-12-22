use super::*;

#[test]
fn hive__import_table__without_name__should_parse() {
  assert_tree!(
    HiveDialect,
    "IMPORT FROM 'hdfs://path/to/export'",
    r#"(ImportTableStatement
  (KeywordImport "IMPORT")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (StringLiteral
    (Whitespace " ")
    (String "'hdfs://path/to/export'")))"#
  );
}
