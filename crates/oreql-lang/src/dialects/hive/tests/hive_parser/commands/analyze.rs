use super::*;

#[test]
fn hive__analyze__table__should_parse() {
  assert_tree!(
    HiveDialect,
    "ANALYZE TABLE t COMPUTE STATISTICS",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordCompute "COMPUTE")
  (Whitespace " ")
  (KeywordStatistics "STATISTICS"))"#
  );
}

#[test]
fn hive__analyze__table_for_columns__should_parse() {
  assert_tree!(
    HiveDialect,
    "ANALYZE TABLE t COMPUTE STATISTICS FOR COLUMNS id, name",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordCompute "COMPUTE")
  (Whitespace " ")
  (KeywordStatistics "STATISTICS")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordColumns "COLUMNS")
  (Whitespace " ")
  (Identifier "id")
  (Comma ",")
  (Whitespace " ")
  (Identifier "name"))"#
  );
}

#[test]
fn hive__analyze__table_partition__should_parse() {
  assert_tree!(
    HiveDialect,
    "ANALYZE TABLE t PARTITION (dt='2024-01-01') COMPUTE STATISTICS",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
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
  (KeywordCompute "COMPUTE")
  (Whitespace " ")
  (KeywordStatistics "STATISTICS"))"#
  );
}
