use super::*;

/// OUTPUT is a SQL Server / T-SQL clause for returning data from DML statements - Redshift does not support it
/// In Redshift, OUTPUT tokenizes as Identifier
#[test]
fn redshift__tokenizer__unsupported_keywords__output__should_tokenize_as_identifier() {
  assert_token_stream!(
    RedshiftDialect,
    "OUTPUT",
    r#"(Identifier "OUTPUT")
(Eof "")"#
  );
}
