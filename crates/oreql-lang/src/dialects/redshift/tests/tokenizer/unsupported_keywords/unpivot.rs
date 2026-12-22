use super::*;

/// UNPIVOT is not supported in Redshift: it tokenizes as Identifier
#[test]
fn redshift__tokenizer__unsupported_keywords__unpivot__should_tokenize_as_identifier() {
  assert_token_stream!(
    RedshiftDialect,
    "UNPIVOT",
    r#"(Identifier "UNPIVOT")
(Eof "")"#
  );
}
