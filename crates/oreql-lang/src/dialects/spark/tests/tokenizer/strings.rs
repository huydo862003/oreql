use super::*;

/// Spark single-quoted string tokenizes as String
#[test]
fn spark__tokenizer__strings__single_quoted__should_tokenize() {
  assert_token_stream!(
    SparkDialect,
    "'hello'",
    r#"(String "'hello'")
(Eof "")"#
  );
}
