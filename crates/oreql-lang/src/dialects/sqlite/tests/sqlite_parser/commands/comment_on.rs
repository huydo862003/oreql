use super::*;

/* unsupported */

/// COMMENT ON TABLE is not supported in SQLite
#[test]
#[ignore]
fn comment_on_table() {
  assert_tree!(
    SqliteDialect,
    "COMMENT ON TABLE t IS 'description'",
    r#"(ErrorNode
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (String "'description'"))"#
  );
}
