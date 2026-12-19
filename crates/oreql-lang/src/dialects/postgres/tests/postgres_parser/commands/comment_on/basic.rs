use super::*;

/// COMMENT ON TABLE
#[test]
fn postgres__comment_on__table__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COMMENT ON TABLE t IS 'my table'",
    r#"(CommentTableStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'my table'")))"#
  );
}

/// COMMENT ON COLUMN
#[test]
fn postgres__comment_on__column__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COMMENT ON COLUMN t.a IS 'my column'",
    r#"(CommentColumnStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (ColumnReference
    (Whitespace " ")
    (Identifier "t")
    (Dot ".")
    (Identifier "a"))
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'my column'")))"#
  );
}

/// COMMENT ON SCHEMA
#[test]
fn postgres__comment_on__schema__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COMMENT ON SCHEMA s IS 'my schema'",
    r#"(CommentSchemaStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (SchemaReference
    (Whitespace " ")
    (Identifier "s"))
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'my schema'")))"#
  );
}
