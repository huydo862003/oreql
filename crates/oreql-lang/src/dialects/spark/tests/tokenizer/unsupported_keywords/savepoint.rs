use super::*;

/// SAVEPOINT is not supported in Spark SQL: it tokenizes as Identifier
#[test]
fn spark__tokenizer__unsupported_keywords__savepoint__should_tokenize_as_identifier() {
  assert_token_stream!(
    SparkDialect,
    "SAVEPOINT",
    r#"(Identifier "SAVEPOINT")
(Eof "")"#
  );
}
