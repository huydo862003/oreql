use super::*;
use crate::OreqlDiagnosticKind;

/// REINDEX is a PostgreSQL-specific command for rebuilding indexes
/// tsql does not have this command - REINDEX tokenizes as Identifier, producing ErrorNode
#[test]
fn tsql__commands__reindex__parses_as_error_node() {
  assert_tree!(
    TsqlDialect,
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
