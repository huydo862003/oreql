use super::*;

/// PIVOT is not supported in Redshift: it tokenizes as Identifier
#[test]
fn redshift__tokenizer__unsupported_keywords__pivot__should_tokenize_as_identifier() {
  assert_token_stream!(
    RedshiftDialect,
    "PIVOT",
    r#"(Identifier "PIVOT")
(Eof "")"#
  );
}
