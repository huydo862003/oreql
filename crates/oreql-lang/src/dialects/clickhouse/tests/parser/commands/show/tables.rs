use super::*;

/// ClickhouseDialect supports SHOW TABLES to list tables
#[test]
fn clickhouse__commands__show__tables__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SHOW TABLES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "TABLES"))"#
  );
}
