use super::*;

#[test]
fn hive__truncate_table__schema_qualified__should_parse() {
  assert_tree!(
    HiveDialect,
    "TRUNCATE TABLE mydb.t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "mydb")
    (Dot ".")
    (Identifier "t")))"#
  );
}
