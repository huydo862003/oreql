use super::*;

/// SET user variable
#[test]
fn mysql__set__user_variable__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SET @var = 1",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (At "@")
  (Identifier "var")
  (Whitespace " ")
  (Eq "=")
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}

/// SET NAMES charset
#[test]
fn mysql__set__names__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SET NAMES utf8",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordNames "NAMES")
  (Whitespace " ")
  (Identifier "utf8"))"#
  );
}

#[test]
fn mysql__set__session_variable__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SET SESSION sql_mode = 'STRICT_ALL_TABLES'",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordSession "SESSION")
  (Whitespace " ")
  (Identifier "sql_mode")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'STRICT_ALL_TABLES'")))"#
  );
}
