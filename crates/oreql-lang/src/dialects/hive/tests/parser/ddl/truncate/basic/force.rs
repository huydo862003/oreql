use super::*;

#[test]
fn hive__truncate_table__force__should_parse() {
  assert_tree!(
    HiveDialect,
    "TRUNCATE TABLE t FORCE",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordForce "FORCE"))"#
  );
}
