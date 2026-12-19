use super::*;

#[test]
fn base__comment_on__with_table__should_parse() {
  assert_tree!(
    "COMMENT ON TABLE users IS 'User accounts'",
    r#"(CommentTableStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'User accounts'")))"#
  );
}

#[test]
fn base__comment_on__with_column__should_parse() {
  assert_tree!(
    "COMMENT ON COLUMN users.email IS 'Primary email'",
    r#"(CommentColumnStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (ColumnReference
    (Whitespace " ")
    (Identifier "users")
    (Dot ".")
    (Identifier "email"))
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'Primary email'")))"#
  );
}
