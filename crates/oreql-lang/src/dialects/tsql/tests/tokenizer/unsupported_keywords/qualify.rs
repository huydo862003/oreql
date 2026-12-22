use super::*;

/// QUALIFY is a Synapse/Fabric window filter clause - T-SQL tokenizes it as a keyword
#[test]
fn tsql__tokenizer__unsupported_keywords__qualify__should_tokenize_as_keyword() {
  assert_token_stream!(
    TsqlDialect,
    "QUALIFY",
    r#"(KeywordQualify "QUALIFY")
(Eof "")"#
  );
}
