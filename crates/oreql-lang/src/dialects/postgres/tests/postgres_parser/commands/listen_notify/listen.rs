use super::*;

/// LISTEN to a channel
#[test]
fn postgres__listen__channel__should_parse() {
  assert_tree!(
    PostgresDialect,
    "LISTEN channel_name",
    r#"(ListenStatement
  (KeywordListen "LISTEN")
  (Whitespace " ")
  (Identifier "channel_name"))"#
  );
}
