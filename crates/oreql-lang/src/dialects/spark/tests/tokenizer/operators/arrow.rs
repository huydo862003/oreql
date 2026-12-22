use super::*;

/// Spark -> JSON path operator tokenizes as Arrow
#[test]
fn spark__tokenizer__operators__arrow__should_tokenize() {
  assert_token_stream!(
    SparkDialect,
    "->",
    r#"(Arrow "->")
(Eof "")"#
  );
}
