use super::*;

/// ClickHouse single-quoted string tokenizes as String
#[test]
fn clickhouse__tokenizer__strings__single_quoted__should_tokenize() {
  assert_token_stream!(
    ClickhouseDialect,
    "'hello'",
    r#"(String "'hello'")
(Eof "")"#
  );
}
