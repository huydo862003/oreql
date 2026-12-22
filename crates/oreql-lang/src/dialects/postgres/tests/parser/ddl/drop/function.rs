use super::*;

/// DROP FUNCTION basic
#[test]
fn postgres__drop_function__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP FUNCTION f()",
    r#"(DropFunctionStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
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
    r#"(DropFunctionStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (KeywordInteger "INTEGER")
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
    r#"(DropProcedureStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (LParen "(")
  (RParen ")"))"#
  );
}
