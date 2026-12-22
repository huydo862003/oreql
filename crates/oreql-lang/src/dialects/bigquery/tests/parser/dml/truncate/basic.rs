use super::*;

/// BigQuery TRUNCATE TABLE
#[test]
fn bigquery__truncate__basic__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "TRUNCATE TABLE t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
