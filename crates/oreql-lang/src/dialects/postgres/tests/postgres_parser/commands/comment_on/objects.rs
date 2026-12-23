use super::*;

#[test]
fn postgres__comment_on__view__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COMMENT ON VIEW emp_view IS 'v'",
    r#"(CommentViewStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "emp_view")
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'v'")))"#
  );
}

#[test]
fn postgres__comment_on__index__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COMMENT ON INDEX idx_emp IS 'i'",
    r#"(CommentIndexStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx_emp")
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'i'")))"#
  );
}

#[test]
fn postgres__comment_on__function__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COMMENT ON FUNCTION fn_calc IS 'f'",
    r#"(CommentFunctionStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "fn_calc")
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'f'")))"#
  );
}

#[test]
fn postgres__comment_on__database__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COMMENT ON DATABASE app_db IS 'd'",
    r#"(CommentDatabaseStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "app_db")
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'d'")))"#
  );
}
