use super::*;

/// DROP FUNCTION basic
#[test]
fn postgres__drop_function__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP FUNCTION f()",
    r#"(ErrorNode
  (LParen "(")
  (RParen ")"))"#
  );
}

/// DROP FUNCTION IF EXISTS with parameter types
#[test]
fn postgres__drop_function__if_exists_with_params__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP FUNCTION IF EXISTS f(INTEGER, TEXT)",
    r#"(ErrorNode
  (LParen "(")
  (KeywordInt "INTEGER")
  (Comma ",")
  (Whitespace " ")
  (KeywordText "TEXT")
  (RParen ")"))"#
  );
}

/// DROP PROCEDURE
#[test]
fn postgres__drop_function__procedure__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP PROCEDURE p()",
    r#"(ErrorNode
  (LParen "(")
  (RParen ")"))"#
  );
}
