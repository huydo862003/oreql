use super::*;

/// MySQL supports backtick-quoted identifiers
#[test]
fn mysql__tokenizer__identifiers__backtick_quoted__should_tokenize() {
  assert_token_stream!(
    MysqlDialect,
    "`my_table`",
    r#"(Identifier "`my_table`")
(Eof "")"#
  );
}
