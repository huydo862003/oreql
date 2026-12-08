use super::*;

/// Tests that a bare identifier is tokenized as Identifier
#[test]
fn bare_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "my_col",
    r#"(Identifier "my_col")
(Eof "")"#
  );
}

/// Tests that a double quoted identifier is tokenized as Identifier
#[test]
fn double_quoted() {
  assert_token_stream!(
    SqliteDialect,
    r#""quoted""#,
    r#"(Identifier "\"quoted\"")
(Eof "")"#
  );
}

/// Tests that a bracket quoted identifier is tokenized as Identifier
#[test]
fn bracket_quoted() {
  assert_token_stream!(
    SqliteDialect,
    "[bracket]",
    r#"(Identifier "[bracket]")
(Eof "")"#
  );
}

/// Tests that a backtick quoted identifier is tokenized as Identifier
#[test]
fn backtick_quoted() {
  assert_token_stream!(
    SqliteDialect,
    "`backtick`",
    r#"(Identifier "`backtick`")
(Eof "")"#
  );
}
