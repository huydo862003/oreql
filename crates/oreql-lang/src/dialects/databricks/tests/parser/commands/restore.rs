use super::*;

/// Databricks RESTORE TABLE to version
#[test]
fn databricks__restore_table__version__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "RESTORE TABLE events TO VERSION AS OF 8",
    r#"(RestoreStatement
  (KeywordRestore "RESTORE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "events")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (KeywordVersion "VERSION")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordOf "OF")
  (Whitespace " ")
  (Number "8"))"#
  );
}
