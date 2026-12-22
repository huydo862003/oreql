use super::*;

#[test]
fn clickhouse__tokenizer__backtick_qualified_name__should_tokenize() {
  assert_token_stream!(
    ClickhouseDialect,
    "`schema`.`table`",
    r#"(Identifier "`schema`")
(Dot ".")
(Identifier "`table`")
(Eof "")"#
  );
}
