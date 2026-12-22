use super::*;

/// Hive CREATE TEMPORARY FUNCTION registers a Java UDF class
#[test]
fn hive__create_function__temporary__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TEMPORARY FUNCTION myFunc AS 'com.example.MyUDF'",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "myFunc")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'com.example.MyUDF'"))"#
  );
}

/// Hive CREATE FUNCTION (permanent) also works without TEMPORARY
#[test]
fn hive__create_function__permanent__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE FUNCTION myFunc AS 'com.example.MyUDF'",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "myFunc")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'com.example.MyUDF'"))"#
  );
}
