use super::*;

#[test]
fn oracle__truncate_table__drop_storage__should_parse() {
  assert_tree!(
    OracleDialect,
    "TRUNCATE TABLE emp DROP STORAGE",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "emp"))
  (Whitespace " ")
  (KeywordDrop "DROP")
  (Whitespace " ")
  (Identifier "STORAGE"))"#
  );
}
