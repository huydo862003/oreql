use super::*;

/// Databricks `SHOW TABLES` lists tables in the current database
#[test]
fn databricks__commands__show__tables__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SHOW TABLES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "TABLES"))"#
  );
}
