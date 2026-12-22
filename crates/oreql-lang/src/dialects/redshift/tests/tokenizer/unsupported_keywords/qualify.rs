use super::*;

/// QUALIFY is not supported in Redshift: it tokenizes as Identifier
#[test]
fn redshift__tokenizer__unsupported_keywords__qualify__should_tokenize_as_identifier() {
  assert_token_stream!(
    RedshiftDialect,
    "QUALIFY",
    r#"(Identifier "QUALIFY")
(Eof "")"#
  );
}
