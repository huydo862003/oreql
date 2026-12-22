use super::*;

#[test]
fn hive__load_data__into_partition__should_parse() {
  assert_tree!(
    HiveDialect,
    "LOAD DATA INPATH '/data/file.csv' INTO TABLE t PARTITION (dt='2024-01-01')",
    r#"(LoadStatement
  (KeywordLoad "LOAD")
  (Whitespace " ")
  (KeywordData "DATA")
  (Whitespace " ")
  (KeywordInpath "INPATH")
  (StringLiteral
    (Whitespace " ")
    (String "'/data/file.csv'"))
  (Whitespace " ")
  (KeywordInto "INTO")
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
    (RParen ")")))"#
  );
}
