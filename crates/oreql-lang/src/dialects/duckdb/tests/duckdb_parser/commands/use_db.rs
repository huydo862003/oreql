use super::*;

#[test]
fn duckdb__use__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "USE mydb",
    r#"(UseStatement
  (KeywordUse "USE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}
