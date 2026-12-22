use super::*;

/// PIVOT is a keyword in Trino
#[test]
fn trino__tokenizer__keywords__pivot__should_tokenize_as_keyword() {
  assert_token_stream!(
    TrinoDialect,
    "PIVOT",
    r#"(KeywordPivot "PIVOT")
(Eof "")"#
  );
}

/// UNPIVOT is a keyword in Trino
#[test]
fn trino__tokenizer__keywords__unpivot__should_tokenize_as_keyword() {
  assert_token_stream!(
    TrinoDialect,
    "UNPIVOT",
    r#"(KeywordUnpivot "UNPIVOT")
(Eof "")"#
  );
}
