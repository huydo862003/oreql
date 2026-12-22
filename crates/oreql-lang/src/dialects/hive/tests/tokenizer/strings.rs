use super::*;

/// Hive single-quoted string tokenizes as String
#[test]
fn hive__tokenizer__strings__single_quoted__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "'hello'",
    r#"(String "'hello'")
(Eof "")"#
  );
}
