use super::*;

/// SAVEPOINT is not supported in Redshift: it tokenizes as Identifier
#[test]
fn redshift__tokenizer__unsupported_keywords__savepoint__should_tokenize_as_identifier() {
  assert_token_stream!(
    RedshiftDialect,
    "SAVEPOINT",
    r#"(Identifier "SAVEPOINT")
(Eof "")"#
  );
}
