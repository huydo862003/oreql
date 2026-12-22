use super::*;

/// `SHOW search_path` behavior - SHOW parses as ShowStatement
#[test]
fn spark__commands__show__search_path__should_parse() {
  assert_tree!(
    SparkDialect,
    "SHOW search_path",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "search_path"))"#
  );
}
