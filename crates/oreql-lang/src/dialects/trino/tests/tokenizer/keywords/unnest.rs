use super::*;

#[test]
fn trino__tokenizer__unnest__should_tokenize() {
  assert_token_stream!(
    TrinoDialect,
    "UNNEST",
    r#"(KeywordUnnest "UNNEST")
(Eof "")"#
  );
}
