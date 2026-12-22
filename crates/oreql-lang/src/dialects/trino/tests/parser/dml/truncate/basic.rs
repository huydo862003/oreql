use super::*;

/// Trino TRUNCATE TABLE
#[test]
fn trino__truncate__basic__should_parse() {
  assert_tree!(
    TrinoDialect,
    "TRUNCATE TABLE t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
