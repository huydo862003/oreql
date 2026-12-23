use super::*;

/// SET statement is not supported in SQLite
#[test]
fn sqlite__set_statement__when_used__should_produce_error_node() {
  assert_tree!(
    SqliteDialect,
    "SET search_path = public",
    r#"(ErrorNode
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "search_path")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (KeywordPublic "public"))"#
  );
}
