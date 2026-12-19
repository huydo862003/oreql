use super::*;

/// NOTIFY a channel with a payload string
#[test]
fn postgres__notify__channel_with_payload__should_parse() {
  assert_tree!(
    PostgresDialect,
    "NOTIFY channel_name, 'payload'",
    r#"(NotifyStatement
  (KeywordNotify "NOTIFY")
  (Whitespace " ")
  (Identifier "channel_name")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'payload'")))"#
  );
}
