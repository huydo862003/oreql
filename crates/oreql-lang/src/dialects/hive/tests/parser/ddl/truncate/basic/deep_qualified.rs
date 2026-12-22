use super::*;

#[test]
fn hive__truncate_table__deep_qualified__should_parse() {
  assert_tree!(
    HiveDialect,
    "TRUNCATE TABLE catalog1.mydb.t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "catalog1")
    (Dot ".")
    (Identifier "mydb")
    (Dot ".")
    (Identifier "t")))"#
  );
}
