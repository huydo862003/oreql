use super::*;

/// Hive `SHOW TABLES` to list all tables in current database
#[test]
fn hive__commands__show__tables__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW TABLES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordTables "TABLES"))"#
  );
}
