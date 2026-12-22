use super::*;

/// Trino supports USE to switch schema/catalog context
#[test]
fn trino__commands__use_statement__should_parse() {
  assert_tree!(
    TrinoDialect,
    "USE mydb",
    r#"(UseStatement
  (KeywordUse "USE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}
