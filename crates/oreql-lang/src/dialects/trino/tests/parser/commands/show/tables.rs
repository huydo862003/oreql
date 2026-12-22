use super::*;

/// TrinoDialect supports SHOW TABLES to list tables
#[test]
fn trino__commands__show__tables__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SHOW TABLES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "TABLES"))"#
  );
}
