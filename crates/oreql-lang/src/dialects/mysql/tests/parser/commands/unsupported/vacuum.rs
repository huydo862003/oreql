use super::*;
use crate::OreqlDiagnosticKind;

/// VACUUM is not a MySQL command: it tokenizes as Identifier, producing ErrorNode
#[test]
fn mysql__commands__vacuum__parses_as_error_node() {
  assert_tree!(
    MysqlDialect,
    "VACUUM",
    r#"(ErrorNode
  (Identifier "VACUUM"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
