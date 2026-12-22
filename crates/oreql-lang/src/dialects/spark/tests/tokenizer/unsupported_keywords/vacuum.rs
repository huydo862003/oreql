use super::*;

/// VACUUM is a PostgreSQL-specific keyword: in Spark it tokenizes as Identifier
#[test]
fn spark__tokenizer__unsupported_keywords__vacuum__should_tokenize_as_identifier() {
  assert_token_stream!(
    SparkDialect,
    "VACUUM",
    r#"(Identifier "VACUUM")
(Eof "")"#
  );
}
