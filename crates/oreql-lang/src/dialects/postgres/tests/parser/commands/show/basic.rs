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

#[test]
fn postgres__show__timezone__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SHOW TIMEZONE",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "TIMEZONE"))"#
  );
}
