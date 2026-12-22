use super::*;

/// Databricks VACUUM removes files no longer referenced by a Delta table
#[test]
fn databricks__commands__vacuum__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "VACUUM t",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
