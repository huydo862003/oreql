use super::*;

/// Hive `SHOW search_path` parses as ShowStatement with Identifier argument
#[test]
fn hive__commands__show__search_path__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW search_path",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "search_path"))"#
  );
}
