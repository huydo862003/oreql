use super::*;

/// OUTPUT is a SQL Server / T-SQL clause for returning data from DML statements - MySQL does not support it
/// In MySQL, OUTPUT tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__output__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "OUTPUT",
    r#"(Identifier "OUTPUT")
(Eof "")"#
  );
}
