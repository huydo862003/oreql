use super::*;

#[test]
fn duckdb__describe__table__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DESCRIBE t",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn duckdb__describe__schema_qualified__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DESCRIBE myschema.t",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "t")))"#
  );
}
