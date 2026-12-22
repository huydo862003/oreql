use super::*;

#[test]
fn hive__import__table__should_parse() {
  assert_tree!(
    HiveDialect,
    "IMPORT TABLE t FROM 'hdfs://path/to/export'",
    r#"(ImportTableStatement
  (KeywordImport "IMPORT")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (StringLiteral
    (Whitespace " ")
    (String "'hdfs://path/to/export'")))"#
  );
}
