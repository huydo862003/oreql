use super::*;

#[test]
fn base__describe__with_table_name__should_parse() {
  assert_tree!(
    "DESCRIBE users",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (TableReference
    (Whitespace " ")
    (Identifier "users")))"#
  );
}
