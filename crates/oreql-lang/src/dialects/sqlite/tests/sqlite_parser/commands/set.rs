use super::*;

/* unsupported */

/// SET statement is not supported in SQLite
#[test]
#[ignore]
fn set_statement() {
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
  (Identifier "public"))"#
  );
}
