use super::*;

/// Hive supports backtick-quoted identifiers
#[test]
fn hive__tokenizer__identifiers__backtick_quoted__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "`my_table`",
    r#"(Identifier "`my_table`")
(Eof "")"#
  );
}
