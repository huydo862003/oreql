use super::*;

#[test]
fn tsql__truncate_table__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "TRUNCATE TABLE dbo.t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t")))"#
  );
}
