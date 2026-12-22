use super::*;

/// Databricks `SHOW TABLES IN mydb` lists tables in a specific database
#[test]
fn databricks__commands__show__tables_in_db__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SHOW TABLES IN mydb",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "TABLES")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}
