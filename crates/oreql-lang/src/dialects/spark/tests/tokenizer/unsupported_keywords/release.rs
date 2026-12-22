use super::*;

/// RELEASE SAVEPOINT is not supported in Spark SQL - RELEASE tokenizes as Identifier
#[test]
fn spark__tokenizer__unsupported_keywords__release__should_tokenize_as_identifier() {
  assert_token_stream!(
    SparkDialect,
    "RELEASE",
    r#"(Identifier "RELEASE")
(Eof "")"#
  );
}
