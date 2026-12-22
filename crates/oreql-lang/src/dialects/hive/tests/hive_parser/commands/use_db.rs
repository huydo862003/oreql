use super::*;

#[test]
fn hive__use__database__should_parse() {
  assert_tree!(
    HiveDialect,
    "USE mydb",
    r#"(UseStatement
  (KeywordUse "USE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}
