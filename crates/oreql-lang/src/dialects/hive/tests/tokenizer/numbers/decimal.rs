use super::*;

#[test]
fn hive__tokenizer__numbers__decimal__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "3.14",
    r#"(Number "3.14")
(Eof "")"#
  );
}
