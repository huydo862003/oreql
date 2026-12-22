use super::*;

/// QUALIFY is not supported in open-source Spark SQL: it tokenizes as Identifier
#[test]
fn spark__tokenizer__unsupported_keywords__qualify__should_tokenize_as_identifier() {
  assert_token_stream!(
    SparkDialect,
    "QUALIFY",
    r#"(Identifier "QUALIFY")
(Eof "")"#
  );
}
