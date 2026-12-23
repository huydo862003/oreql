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
