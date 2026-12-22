use super::*;

/// NOTIFY a channel
#[test]
fn postgres__notify__channel__should_parse() {
  assert_tree!(
    PostgresDialect,
    "NOTIFY channel_name",
    r#"(NotifyStatement
  (KeywordNotify "NOTIFY")
  (Whitespace " ")
  (Identifier "channel_name"))"#
  );
}
