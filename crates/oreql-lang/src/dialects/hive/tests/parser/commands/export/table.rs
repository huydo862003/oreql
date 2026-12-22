use super::*;

#[test]
fn hive__export__table__should_parse() {
  assert_tree!(
    HiveDialect,
    "EXPORT TABLE t TO 'hdfs://path/to/export'",
    r#"(ExportTableStatement
  (KeywordExport "EXPORT")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordTo "TO")
  (StringLiteral
    (Whitespace " ")
    (String "'hdfs://path/to/export'")))"#
  );
}
