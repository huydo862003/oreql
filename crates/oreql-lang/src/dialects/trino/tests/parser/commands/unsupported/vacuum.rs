use super::*;
use crate::OreqlDiagnosticKind;

/// VACUUM is a PostgreSQL-specific maintenance command
/// trino does not support VACUUM: it tokenizes as Identifier, producing ErrorNode
#[test]
fn trino__commands__vacuum__parses_as_error_node() {
  assert_tree!(
    TrinoDialect,
    "VACUUM t",
    r#"(ErrorNode
  (Identifier "VACUUM")
  (Whitespace " ")
  (Identifier "t"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
