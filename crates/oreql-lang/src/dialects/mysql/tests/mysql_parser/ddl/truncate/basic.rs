use super::*;

/// TRUNCATE TABLE statement
#[test]
fn mysql__truncate_table__basic__should_parse() {
  assert_tree!(
    MysqlDialect,
    "TRUNCATE TABLE t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
