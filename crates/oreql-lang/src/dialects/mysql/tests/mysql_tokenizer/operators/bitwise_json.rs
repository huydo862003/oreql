use super::*;

/// Tests that bitwise operators are tokenized correctly
#[test]
fn mysql__bitwise_operators__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "&",
    r#"(Amp "&")
(Eof "")"#
  );
  assert_token_stream!(
    MysqlDialect,
    "|",
    r#"(Pipe "|")
(Eof "")"#
  );
  assert_token_stream!(
    MysqlDialect,
    "~",
    r#"(Tilde "~")
(Eof "")"#
  );
  assert_token_stream!(
    MysqlDialect,
    "^",
    r#"(Caret "^")
(Eof "")"#
  );
}

/* bitwise shift */

/// Tests that bitwise shift operators are tokenized as single tokens
#[test]
fn mysql__bitwise_shift__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "<<",
    r#"(DLt "<<")
(Eof "")"#
  );
  assert_token_stream!(
    MysqlDialect,
    ">>",
    r#"(DGt ">>")
(Eof "")"#
  );
}

/* json */

/// Tests that JSON operators are tokenized correctly
#[test]
fn mysql__json_operators__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "->",
    r#"(Arrow "->")
(Eof "")"#
  );
  assert_token_stream!(
    MysqlDialect,
    "->>",
    r#"(DArrow "->>")
(Eof "")"#
  );
}
