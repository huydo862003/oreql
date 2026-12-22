use super::*;

/// `SHOW search_path` behavior - SHOW parses as ShowStatement
#[test]
fn databricks__commands__show__search_path__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SHOW search_path",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "search_path"))"#
  );
}
