use super::*;

#[test]
fn hive__tokenizer__single_quoted_string__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "'hello'",
    r#"(String "'hello'")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__escaped_single_quote__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "'it''s'",
    r#"(String "'it''s'")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__empty_string__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "''",
    r#"(String "''")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__string_with_path__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "'/data/warehouse/t'",
    r#"(String "'/data/warehouse/t'")
(Eof "")"#
  );
}
