use super::*;

#[test]
fn base__describe__with_table_name__should_parse() {
  assert_tree!(
    "DESCRIBE users",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (Identifier "users"))"#
  );
}

#[test]
fn base__describe__schema_qualified__should_parse() {
  assert_tree!(
    "DESCRIBE myschema.orders",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "orders")))"#
  );
}

#[test]
fn base__describe__extended__should_parse() {
  assert_tree!(
    "DESCRIBE EXTENDED users",
    r#"(ErrorNode
  (Whitespace " ")
  (Identifier "users"))"#
  );
}
