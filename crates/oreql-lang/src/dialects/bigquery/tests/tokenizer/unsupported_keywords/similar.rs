use super::*;

/// SIMILAR is not a registered keyword in BigQuery: only the full "SIMILAR TO" sequence
/// is a keyword: the word SIMILAR alone tokenizes as a plain Identifier
#[test]
fn bigquery__tokenizer__similar__is_identifier() {
  assert_token_stream!(
    BigqueryDialect,
    "SIMILAR",
    "(Identifier \"SIMILAR\")\n(Eof \"\")"
  );
}
