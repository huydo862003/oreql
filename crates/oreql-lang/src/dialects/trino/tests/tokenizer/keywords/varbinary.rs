use super::*;

#[test]
fn trino__tokenizer__varbinary__should_tokenize() {
  assert_token_stream!(
    TrinoDialect,
    "VARBINARY",
    r#"(KeywordVarbinary "VARBINARY")
(Eof "")"#
  );
}
