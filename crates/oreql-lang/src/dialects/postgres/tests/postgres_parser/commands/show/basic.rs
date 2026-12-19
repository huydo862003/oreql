use super::*;

/// SHOW a configuration variable
#[test]
fn postgres__show__search_path__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SHOW search_path",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "search_path"))"#
  );
}

/// SHOW ALL configuration variables
#[test]
fn postgres__show__all__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SHOW ALL",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordAll "ALL"))"#
  );
}
