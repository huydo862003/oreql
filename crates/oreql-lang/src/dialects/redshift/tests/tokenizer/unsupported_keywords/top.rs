use super::*;

/// TOP is a SQL Server / T-SQL clause for limiting rows - Redshift uses LIMIT instead
/// In Redshift, TOP tokenizes as Identifier
#[test]
fn redshift__tokenizer__unsupported_keywords__top__should_tokenize_as_identifier() {
  assert_token_stream!(
    RedshiftDialect,
    "TOP",
    r#"(Identifier "TOP")
(Eof "")"#
  );
}
