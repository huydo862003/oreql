use super::*;

#[test]
fn redshift__commands__describe__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DESCRIBE t",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
