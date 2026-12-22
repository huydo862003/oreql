use super::*;

#[test]
fn duckdb__comment_on__table__null__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COMMENT ON TABLE t IS NULL",
    r#"(CommentTableStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordIs "IS")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}

#[test]
fn duckdb__comment_on__view__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COMMENT ON VIEW v IS 'my view'",
    r#"(CommentViewStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'my view'")))"#
  );
}

#[test]
fn duckdb__comment_on__schema_qualified_column__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COMMENT ON COLUMN myschema.t.col IS 'col doc'",
    r#"(CommentColumnStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "t")
    (Dot ".")
    (Identifier "col"))
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'col doc'")))"#
  );
}

#[test]
fn duckdb__comment_on__table__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COMMENT ON TABLE t IS 'my table'",
    r#"(CommentTableStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'my table'")))"#
  );
}

#[test]
fn duckdb__comment_on__column__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COMMENT ON COLUMN t.col IS 'my column'",
    r#"(CommentColumnStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (DotExpression
    (Whitespace " ")
    (Identifier "t")
    (Dot ".")
    (Identifier "col"))
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'my column'")))"#
  );
}
