use super::*;

/// Tests that a single-quoted string is tokenized as String
#[test]
fn postgres__tokenizer__single_quoted__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "'hello'",
    r#"(String "'hello'")
(Eof "")"#
  );
}
