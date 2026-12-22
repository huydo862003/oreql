use super::*;
use crate::OreqlDiagnosticKind;

/// REINDEX is a PostgreSQL-specific command for rebuilding indexes
/// bigquery does not have this command - REINDEX tokenizes as Identifier, producing ErrorNode
#[test]
fn bigquery__commands__reindex__parses_as_error_node() {
  assert_tree!(
    BigqueryDialect,
    "REINDEX TABLE t",
    r#"(ErrorNode
  (Identifier "REINDEX")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
