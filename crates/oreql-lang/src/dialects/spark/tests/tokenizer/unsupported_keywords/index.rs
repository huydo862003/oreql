use super::*;

/// INDEX has no parser support in Spark SQL: it tokenizes as Identifier
#[test]
fn spark__tokenizer__unsupported_keywords__index__should_tokenize_as_identifier() {
  assert_token_stream!(
    SparkDialect,
    "INDEX",
    r#"(Identifier "INDEX")
(Eof "")"#
  );
}
