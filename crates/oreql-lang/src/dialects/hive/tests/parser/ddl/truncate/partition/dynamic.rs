use super::*;

#[test]
fn hive__truncate_table__partition__dynamic__should_parse() {
  assert_tree!(
    HiveDialect,
    "TRUNCATE TABLE t PARTITION (dt)",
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
    (Identifier "dt")
    (RParen ")")))"#
  );
}
