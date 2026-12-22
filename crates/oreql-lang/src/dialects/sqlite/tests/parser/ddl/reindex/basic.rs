use super::*;

#[test]
fn sqlite__reindex__table__should_parse() {
  assert_tree!(
    SqliteDialect,
    "REINDEX my_table",
    r#"(ReindexStatement
  (KeywordReindex "REINDEX")
  (Whitespace " ")
  (Identifier "my_table"))"#
  );
}
