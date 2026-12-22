use super::*;

#[test]
fn hive__truncate_table__partition__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"TRUNCATE TABLE t PARTITION (dt='2024-01-01')"#,
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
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
