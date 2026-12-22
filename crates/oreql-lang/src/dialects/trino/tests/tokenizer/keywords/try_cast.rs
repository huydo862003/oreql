use super::*;

#[test]
fn trino__tokenizer__try_cast__should_tokenize() {
  assert_token_stream!(
    TrinoDialect,
    "TRY_CAST",
    r#"(KeywordTryCast "TRY_CAST")
(Eof "")"#
  );
}
