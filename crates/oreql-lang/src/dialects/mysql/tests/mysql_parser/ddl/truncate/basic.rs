use super::*;

/// TRUNCATE TABLE statement
#[test]
fn mysql__truncate_table() {
  assert_tree!(
    MysqlDialect,
    "TRUNCATE TABLE t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}
