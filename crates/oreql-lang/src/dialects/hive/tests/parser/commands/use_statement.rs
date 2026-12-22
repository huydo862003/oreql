use super::*;

/// Hive `USE db` to switch databases
#[test]
fn hive__commands__use_statement__should_parse() {
  assert_tree!(
    HiveDialect,
    "USE mydb",
    r#"(UseStatement
  (KeywordUse "USE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}
