use super::*;

/// Spark ->> JSON path operator tokenizes as DArrow
#[test]
fn spark__tokenizer__operators__darrow__should_tokenize() {
  assert_token_stream!(
    SparkDialect,
    "->>",
    r#"(DArrow "->>")
(Eof "")"#
  );
}
