use super::*;

/// BigqueryDialect supports SHOW TABLES to list tables
#[test]
fn bigquery__commands__show__tables__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SHOW TABLES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "TABLES"))"#
  );
}
