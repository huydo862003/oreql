use super::*;

#[test]
fn hive__truncate_table__basic__should_parse() {
  assert_tree!(
    HiveDialect,
    "TRUNCATE TABLE t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t")"#
  );
}

#[test]
fn hive__truncate_table__partition__should_parse() {
  assert_tree!(
    HiveDialect,
    "TRUNCATE TABLE t PARTITION (dt='2024-01-01')",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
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
