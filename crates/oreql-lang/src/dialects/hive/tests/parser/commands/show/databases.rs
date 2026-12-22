use super::*;

/// Hive `SHOW DATABASES` to list all databases
#[test]
fn hive__commands__show__databases__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW DATABASES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordDatabases "DATABASES"))"#
  );
}
