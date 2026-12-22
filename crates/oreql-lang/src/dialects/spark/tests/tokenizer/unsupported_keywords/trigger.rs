use super::*;

/// TRIGGER is a SQL trigger keyword - Spark SQL has no trigger support, so it tokenizes as Identifier
#[test]
fn spark__tokenizer__unsupported_keywords__trigger__should_tokenize_as_identifier() {
  assert_token_stream!(
    SparkDialect,
    "TRIGGER",
    r#"(Identifier "TRIGGER")
(Eof "")"#
  );
}
