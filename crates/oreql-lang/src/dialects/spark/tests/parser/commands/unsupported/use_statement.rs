use super::*;
use crate::OreqlDiagnosticKind;

/// USE is not a Spark command - USE tokenizes as Identifier, producing ErrorNode
#[test]
fn spark__commands__use_statement__parses_as_error_node() {
  assert_tree!(
    SparkDialect,
    "USE mydb",
    r#"(ErrorNode
  (Identifier "USE")
  (Whitespace " ")
  (Identifier "mydb"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
