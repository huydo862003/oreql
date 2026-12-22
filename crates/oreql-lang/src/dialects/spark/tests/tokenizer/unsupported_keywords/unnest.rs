use super::*;

/// UNNEST is not used in Spark SQL (which uses LATERAL VIEW explode() instead): it tokenizes as Identifier
#[test]
fn spark__tokenizer__unsupported_keywords__unnest__should_tokenize_as_identifier() {
  assert_token_stream!(
    SparkDialect,
    "UNNEST",
    r#"(Identifier "UNNEST")
(Eof "")"#
  );
}
