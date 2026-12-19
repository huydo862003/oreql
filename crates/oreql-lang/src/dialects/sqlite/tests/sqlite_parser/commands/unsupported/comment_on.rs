use super::*;

/// COMMENT ON TABLE is not supported in SQLite
#[test]
fn sqlite__comment_on_statement__when_used__should_produce_error_node() {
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
