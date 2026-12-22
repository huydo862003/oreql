use super::*;

/// Redshift :: type cast operator tokenizes as DColon
#[test]
fn redshift__tokenizer__operators__double_colon__should_tokenize() {
  assert_token_stream!(
    RedshiftDialect,
    "::",
    r#"(DColon "::")
(Eof "")"#
  );
}
