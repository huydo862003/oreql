use super::*;

/// DBCC is a SQL Server / T-SQL admin command - Oracle tokenizes it as a plain Identifier
#[test]
fn oracle__tokenizer__unsupported_keywords__dbcc__should_tokenize_as_identifier() {
  assert_token_stream!(
    OracleDialect,
    "DBCC",
    r#"(Identifier "DBCC")
(Eof "")"#
  );
}
