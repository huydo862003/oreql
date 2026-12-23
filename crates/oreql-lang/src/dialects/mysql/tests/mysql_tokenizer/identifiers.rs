use super::*;

/// Tests that a bare identifier is tokenized as Identifier
#[test]
fn mysql__bare_identifier__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "my_col",
    r#"(Identifier "my_col")
(Eof "")"#
  );
}

/// Tests that a double quoted identifier is tokenized as Identifier
#[test]
fn mysql__double_quoted__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    r#""quoted""#,
    r#"(Identifier "\"quoted\"")
(Eof "")"#
  );
}

/// Tests that a backtick quoted identifier is tokenized as Identifier
#[test]
fn mysql__backtick_quoted__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "`backtick`",
    r#"(Identifier "`backtick`")
(Eof "")"#
  );
}

/// Tests that a backtick quoted identifier with spaces is tokenized as Identifier
#[test]
fn mysql__backtick_quoted_with_spaces__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "`my column`",
    r#"(Identifier "`my column`")
(Eof "")"#
  );
}
