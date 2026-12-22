use super::*;

/// Spark supports backtick-quoted identifiers
#[test]
fn spark__tokenizer__identifiers__backtick_quoted__should_tokenize() {
  assert_token_stream!(
    SparkDialect,
    "`my_table`",
    r#"(Identifier "`my_table`")
(Eof "")"#
  );
}
