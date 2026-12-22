use super::*;

/// Databricks `DESCRIBE DETAIL` - DETAIL is a prefix modifier consumed before the table name
#[test]
fn databricks__commands__describe_detail__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "DESCRIBE DETAIL",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (KeywordDetail "DETAIL"))"#
  );
}
