use super::*;

#[test]
fn bigquery__drop__basic__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "DROP TABLE t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
