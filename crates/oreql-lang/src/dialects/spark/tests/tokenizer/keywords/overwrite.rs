use super::*;

#[test]
fn spark__tokenizer__overwrite__should_tokenize() {
  assert_token_stream!(
    SparkDialect,
    "OVERWRITE",
    r#"(KeywordOverwrite "OVERWRITE")
(Eof "")"#
  );
}
