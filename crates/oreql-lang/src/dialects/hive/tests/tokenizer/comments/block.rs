use super::*;

#[test]
fn hive__tokenizer__comments__block__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "/* hello */",
    r#"(BlockComment "/* hello */")
(Eof "")"#
  );
}
