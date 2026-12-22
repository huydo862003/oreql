use super::*;

#[test]
fn hive__tokenizer__bare_identifier__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "my_col",
    r#"(Identifier "my_col")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__backtick_identifier__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"`my col`"#,
    r#"(Identifier "`my col`")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__double_quoted_identifier__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#""my col""#,
    r#"(Identifier "\"my col\"")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__backtick_identifier_with_keyword__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"`select`"#,
    r#"(Identifier "`select`")
(Eof "")"#
  );
}
