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
