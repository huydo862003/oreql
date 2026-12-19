use super::*;

/// Tests that a bare identifier is tokenized as Identifier
#[test]
fn sqlite__bare_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "my_col",
    r#"(Identifier "my_col")
(Eof "")"#
  );
}

/// Tests that a double quoted identifier is tokenized as Identifier
#[test]
fn sqlite__double_quoted() {
  assert_token_stream!(
    SqliteDialect,
    r#""quoted""#,
    r#"(Identifier "\"quoted\"")
(Eof "")"#
  );
}

/// Tests that a bracket quoted identifier is tokenized as Identifier
#[test]
fn sqlite__bracket_quoted() {
  assert_token_stream!(
    SqliteDialect,
    "[bracket]",
    r#"(Identifier "[bracket]")
(Eof "")"#
  );
}

/// Tests that a backtick quoted identifier is tokenized as Identifier
#[test]
fn sqlite__backtick_quoted() {
  assert_token_stream!(
    SqliteDialect,
    "`backtick`",
    r#"(Identifier "`backtick`")
(Eof "")"#
  );
}
