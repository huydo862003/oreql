use super::*;
use crate::OreqlDiagnosticKind;

/// REINDEX is a PostgreSQL-specific command for rebuilding indexes
/// hive does not have this command - REINDEX tokenizes as Identifier, producing ErrorNode
#[test]
fn hive__commands__reindex__parses_as_error_node() {
  assert_tree!(
    HiveDialect,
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
