use super::*;

/// PostgreSQL `UNLISTEN channel`: stop listening on a notification channel
#[test]
fn postgres__unlisten__channel__should_parse() {
  assert_tree!(
    PostgresDialect,
    "UNLISTEN channel",
    r#"(UnlistenStatement
  (KeywordUnlisten "UNLISTEN")
  (Whitespace " ")
  (Identifier "channel"))"#
  );
}

/// PostgreSQL `UNLISTEN *`: stop listening on all channels
#[test]
fn postgres__unlisten__all__should_parse() {
  assert_tree!(
    PostgresDialect,
    "UNLISTEN *",
    r#"(UnlistenStatement
  (KeywordUnlisten "UNLISTEN")
  (Whitespace " ")
  (Star "*"))"#
  );
}
