use super::*;
use crate::OreqlDiagnosticKind;

/// ANALYZE TABLE is not a Snowflake command - ANALYZE tokenizes as Identifier, producing ErrorNode
#[test]
fn snowflake__commands__analyze__parses_as_error_node() {
  assert_tree!(
    SnowflakeDialect,
    "ANALYZE TABLE t",
    r#"(ErrorNode
  (Identifier "ANALYZE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
