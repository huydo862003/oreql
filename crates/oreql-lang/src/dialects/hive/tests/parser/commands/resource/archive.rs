use super::*;

#[test]
fn hive__add_resource__archive__should_parse() {
  assert_tree!(
    HiveDialect,
    "ADD ARCHIVE '/path/to/my.zip'",
    r#"(AddResourceStatement
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordArchive "ARCHIVE")
  (StringLiteral
    (Whitespace " ")
    (String "'/path/to/my.zip'")))"#
  );
}
