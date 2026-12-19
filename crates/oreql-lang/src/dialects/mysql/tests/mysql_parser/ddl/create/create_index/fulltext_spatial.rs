use super::*;

#[test]
fn mysql__create_index__fulltext__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE FULLTEXT INDEX idx_ft ON docs (body)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (IndexTypeModifier
    (Whitespace " ")
    (KeywordFulltext "FULLTEXT"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx_ft")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "docs"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "body"))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__create_index__spatial__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE SPATIAL INDEX idx_sp ON geo (shape)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (IndexTypeModifier
    (Whitespace " ")
    (KeywordSpatial "SPATIAL"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx_sp")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "geo"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "shape"))
  (RParen ")"))"#
  );
}
