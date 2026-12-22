use super::*;
use crate::OreqlDiagnosticKind;

/// CACHE TABLE is a Spark SQL-specific statement
/// Hive does not support CACHE: it tokenizes as Identifier, producing ErrorNode
#[test]
fn hive__commands__cache__parses_as_error_node() {
  assert_tree!(
    HiveDialect,
    "CACHE TABLE t",
    r#"(ErrorNode
  (Identifier "CACHE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
