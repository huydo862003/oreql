use super::*;

/// RELEASE SAVEPOINT is not supported in Redshift - RELEASE tokenizes as Identifier
#[test]
fn redshift__tokenizer__unsupported_keywords__release__should_tokenize_as_identifier() {
  assert_token_stream!(
    RedshiftDialect,
    "RELEASE",
    r#"(Identifier "RELEASE")
(Eof "")"#
  );
}
