use super::*;

#[test]
fn mysql__comment_on__table__should_parse() {
  assert_tree!(
    MysqlDialect,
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
fn mysql__comment_on__column__should_parse() {
  assert_tree!(
    MysqlDialect,
    "COMMENT ON COLUMN t.col IS 'column comment'",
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
    (String "'column comment'")))"#
  );
}
