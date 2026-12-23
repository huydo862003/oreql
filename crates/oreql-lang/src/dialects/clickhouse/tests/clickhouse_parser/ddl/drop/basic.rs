use super::*;

#[test]
fn clickhouse__drop_table__basic__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "DROP TABLE t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
