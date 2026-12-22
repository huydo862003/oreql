use super::*;

/// UNPIVOT is a SQL Server / T-SQL clause for rotating columns into rows - SQLite does not support it
/// In SQLite, UNPIVOT tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__unpivot__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "UNPIVOT",
    r#"(Identifier "UNPIVOT")
(Eof "")"#
  );
}
