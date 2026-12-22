use super::*;

#[test]
fn hive__add_resource__jar__should_parse() {
  assert_tree!(
    HiveDialect,
    "ADD JAR '/path/to/my.jar'",
    r#"(AddResourceStatement
  (KeywordAdd "ADD")
  (Whitespace " ")
  (Identifier "JAR")
  (StringLiteral
    (Whitespace " ")
    (String "'/path/to/my.jar'")))"#
  );
}
