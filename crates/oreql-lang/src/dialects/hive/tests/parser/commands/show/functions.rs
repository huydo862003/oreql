use super::*;

/// Hive `SHOW FUNCTIONS`: list all functions
#[test]
fn hive__show_functions__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW FUNCTIONS",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "FUNCTIONS"))"#
  );
}
