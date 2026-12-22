use super::*;

/// Trino single-quoted string tokenizes as String
#[test]
fn trino__tokenizer__strings__single_quoted__should_tokenize() {
  assert_token_stream!(
    TrinoDialect,
    "'hello'",
    r#"(String "'hello'")
(Eof "")"#
  );
}
