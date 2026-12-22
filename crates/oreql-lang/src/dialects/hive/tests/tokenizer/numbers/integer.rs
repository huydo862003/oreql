use super::*;

#[test]
fn hive__tokenizer__numbers__integer__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "42",
    r#"(Number "42")
(Eof "")"#
  );
}
