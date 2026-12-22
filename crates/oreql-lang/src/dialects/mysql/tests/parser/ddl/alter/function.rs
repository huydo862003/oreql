use super::*;

/// MySQL ALTER FUNCTION f SQL SECURITY DEFINER
#[test]
fn mysql__alter_function__sql_security__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER FUNCTION f SQL SECURITY DEFINER",
    r#"(AlterFunctionStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (Whitespace " ")
  (KeywordSqlSecurity "SQL SECURITY")
  (Whitespace " ")
  (KeywordDefiner "DEFINER"))"#
  );
}

/// MySQL ALTER FUNCTION f COMMENT 'text'
#[test]
fn mysql__alter_function__comment__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER FUNCTION f COMMENT 'text'",
    r#"(AlterFunctionStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (CommentProperty
    (Whitespace " ")
    (KeywordComment "COMMENT")
    (StringLiteral
      (Whitespace " ")
      (String "'text'"))))"#
  );
}
