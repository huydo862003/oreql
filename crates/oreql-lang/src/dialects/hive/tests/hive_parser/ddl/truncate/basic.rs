use super::*;

#[test]
fn hive__truncate_table__basic__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"TRUNCATE TABLE t"#,
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
