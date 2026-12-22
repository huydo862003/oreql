use super::*;

#[test]
fn hive__import_table__with_location__should_parse() {
  assert_tree!(
    HiveDialect,
    "IMPORT TABLE t FROM 'hdfs://src' LOCATION 'hdfs://dst'",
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
    (String "'hdfs://src'"))
  (Whitespace " ")
  (KeywordLocation "LOCATION")
  (StringLiteral
    (Whitespace " ")
    (String "'hdfs://dst'")))"#
  );
}
