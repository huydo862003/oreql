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
  (Whitespace " ")
  (Identifier "users")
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
  (DotExpression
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

#[test]
fn base__comment_on__with_view__should_parse() {
  assert_tree!(
    "COMMENT ON VIEW my_view IS 'View description'",
    r#"(CommentViewStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "my_view")
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'View description'")))"#
  );
}

#[test]
fn base__comment_on__with_schema__should_parse() {
  assert_tree!(
    "COMMENT ON SCHEMA myschema IS 'Schema description'",
    r#"(CommentSchemaStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema")
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'Schema description'")))"#
  );
}

#[test]
fn base__comment_on__with_database__should_parse() {
  assert_tree!(
    "COMMENT ON DATABASE mydb IS 'Database description'",
    r#"(CommentDatabaseStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb")
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'Database description'")))"#
  );
}
