use super::*;

#[test]
fn hive__add_resource__file__should_parse() {
  assert_tree!(
    HiveDialect,
    "ADD FILE '/path/to/my.py'",
    r#"(AddResourceStatement
  (KeywordAdd "ADD")
  (Whitespace " ")
  (Identifier "FILE")
  (StringLiteral
    (Whitespace " ")
    (String "'/path/to/my.py'")))"#
  );
}
