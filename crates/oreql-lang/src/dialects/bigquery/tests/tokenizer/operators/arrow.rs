use super::*;

/// BigQuery uses -> for JSON/struct field access and ->> for text extraction
#[test]
fn bigquery__tokenizer__operators__arrow__should_tokenize() {
  assert_token_stream!(
    BigqueryDialect,
    "-> ->>",
    r#"(Arrow "->")
(Whitespace " ")
(DArrow "->>")
(Eof "")"#
  );
}
