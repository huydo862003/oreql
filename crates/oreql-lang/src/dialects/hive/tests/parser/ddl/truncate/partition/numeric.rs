use super::*;

#[test]
fn hive__truncate_table__partition__numeric__should_parse() {
  assert_tree!(
    HiveDialect,
    "TRUNCATE TABLE t PARTITION (year=2024)",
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
      (Identifier "year")
      (Operator
        (Eq "="))
      (NumberLiteral
        (Number "2024")))
    (RParen ")")))"#
  );
}
