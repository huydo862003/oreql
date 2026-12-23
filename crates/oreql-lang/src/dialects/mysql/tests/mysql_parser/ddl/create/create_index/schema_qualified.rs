use super::*;

/// CREATE INDEX with schema-qualified name (currently produces error node)
#[test]
fn mysql__create_index__schema_qualified__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE INDEX mydb.idx ON t (a)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (DotExpression
    (Whitespace " ")
    (Identifier "mydb")
    (Dot ".")
    (Identifier "idx"))
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "a"))
  (RParen ")"))"#
  );
}
