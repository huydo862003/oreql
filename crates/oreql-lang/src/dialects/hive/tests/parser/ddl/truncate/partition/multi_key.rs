use super::*;

#[test]
fn hive__truncate_table__partition__multi_key__should_parse() {
  assert_tree!(
    HiveDialect,
    "TRUNCATE TABLE t PARTITION (dt='2024-01-01', region='us')",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordPartition "PARTITION")
  (TupleExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "dt")
      (Operator
        (Eq "="))
      (StringLiteral
        (String "'2024-01-01'")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "region")
      (Operator
        (Eq "="))
      (StringLiteral
        (String "'us'")))
    (RParen ")")))"#
  );
}
