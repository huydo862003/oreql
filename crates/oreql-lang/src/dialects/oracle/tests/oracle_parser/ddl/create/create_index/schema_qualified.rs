use super::*;

#[test]
fn oracle__create_index__schema_qualified__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE INDEX idx ON myschema.t (col)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "col"))
  (RParen ")"))"#
  );
}
