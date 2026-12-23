use super::*;

#[test]
fn oracle__comment_on__table__should_parse() {
  assert_tree!(
    OracleDialect,
    "COMMENT ON TABLE emp IS 'Employee table'",
    r#"(CommentTableStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "emp")
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'Employee table'")))"#
  );
}
