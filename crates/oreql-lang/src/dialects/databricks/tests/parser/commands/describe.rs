use super::*;

/// Databricks supports DESCRIBE to show table or column details
#[test]
fn databricks__commands__describe__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "DESCRIBE t",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// Databricks DESCRIBE HISTORY t
#[test]
fn databricks__commands__describe_history__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "DESCRIBE HISTORY t",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (KeywordHistory "HISTORY")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
