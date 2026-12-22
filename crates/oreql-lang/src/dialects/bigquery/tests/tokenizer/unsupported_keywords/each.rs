use super::*;

/// EACH is a trigger keyword (FOR EACH ROW) - BigQuery does not support DDL triggers, so it tokenizes as Identifier
#[test]
fn bigquery__tokenizer__unsupported_keywords__each__should_tokenize_as_identifier() {
  assert_token_stream!(
    BigqueryDialect,
    "EACH",
    r#"(Identifier "EACH")
(Eof "")"#
  );
}
