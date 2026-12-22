use super::*;

#[test]
fn hive__truncate_table__partition__schema_qualified__should_parse() {
  assert_tree!(
    HiveDialect,
    "TRUNCATE TABLE mydb.t PARTITION (dt='2024-01-01')",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "mydb")
    (Dot ".")
    (Identifier "t"))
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
