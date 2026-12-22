use super::*;

/// TOP is a SQL Server / T-SQL clause for limiting rows - MySQL uses LIMIT instead
/// In MySQL, TOP tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__top__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "TOP",
    r#"(Identifier "TOP")
(Eof "")"#
  );
}
