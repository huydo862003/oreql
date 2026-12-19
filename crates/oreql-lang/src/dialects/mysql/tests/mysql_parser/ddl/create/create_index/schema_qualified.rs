use super::*;

/// CREATE INDEX with schema-qualified name (currently produces error node)
#[test]
fn mysql__create_index__schema_qualified() {
  assert_tree!(
    MysqlDialect,
    "CREATE INDEX mydb.idx ON t (a)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "mydb")
  (ErrorNode
    (Dot ".")
    (Identifier "idx"))
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "a"))
  (RParen ")"))"#
  );
}
