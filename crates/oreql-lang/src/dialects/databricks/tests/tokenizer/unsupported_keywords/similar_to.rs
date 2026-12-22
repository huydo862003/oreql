use super::*;

/// SIMILAR TO as a compound keyword is a PostgreSQL-style pattern operator - Databricks does not support it
/// In Databricks, SIMILAR tokenizes as Identifier and TO tokenizes as KeywordTo
#[test]
fn databricks__tokenizer__unsupported_keywords__similar_to__should_tokenize_as_identifier_and_keyword()
 {
  assert_token_stream!(
    DatabricksDialect,
    "SIMILAR TO",
    r#"(Identifier "SIMILAR")
(Whitespace " ")
(KeywordTo "TO")
(Eof "")"#
  );
}
