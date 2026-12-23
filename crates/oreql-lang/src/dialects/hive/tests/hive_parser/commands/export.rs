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

#[test]
fn hive__export_table__with_partition__should_parse() {
  assert_tree!(
    HiveDialect,
    "EXPORT TABLE t PARTITION (dt='2024-01-01') TO 'hdfs://path/to/export'",
    r#"(ExportTableStatement
  (KeywordExport "EXPORT")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordPartition "PARTITION")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "dt")
      (Operator
        (Eq "="))
      (StringLiteral
        (String "'2024-01-01'")))
    (RParen ")"))
  (Whitespace " ")
  (KeywordTo "TO")
  (StringLiteral
    (Whitespace " ")
    (String "'hdfs://path/to/export'")))"#
  );
}
