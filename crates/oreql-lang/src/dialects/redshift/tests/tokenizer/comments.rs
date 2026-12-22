use super::*;

#[test]
fn redshift__tokenizer__comments__inline__should_tokenize() {
  assert_token_stream!(
    RedshiftDialect,
    "-- hello",
    r#"(LineComment "-- hello")
(Eof "")"#
  );
}

#[test]
fn redshift__tokenizer__comments__block__should_tokenize() {
  assert_token_stream!(
    RedshiftDialect,
    "/* hello */",
    r#"(BlockComment "/* hello */")
(Eof "")"#
  );
}
