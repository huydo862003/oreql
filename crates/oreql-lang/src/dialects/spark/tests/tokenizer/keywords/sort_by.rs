use super::*;

#[test]
fn spark__tokenizer__sort_by__should_tokenize() {
  assert_token_stream!(
    SparkDialect,
    "SORT BY",
    r#"(KeywordSortBy "SORT BY")
(Eof "")"#
  );
}
