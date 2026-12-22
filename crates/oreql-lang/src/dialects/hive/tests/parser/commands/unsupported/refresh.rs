use super::*;
use crate::OreqlDiagnosticKind;

/// REFRESH MATERIALIZED VIEW is a PostgreSQL command - Hive has the REFRESH keyword
/// but no parser handler for this form, producing ErrorNode
#[test]
fn hive__commands__refresh__parses_as_error_node() {
  assert_tree!(
    HiveDialect,
    "REFRESH MATERIALIZED VIEW mv",
    r#"(ErrorNode
  (Identifier "REFRESH")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "mv"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
