use super::*;

#[test]
fn hive__tokenizer__comments__inline__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "-- hello",
    r#"(LineComment "-- hello")
(Eof "")"#
  );
}
