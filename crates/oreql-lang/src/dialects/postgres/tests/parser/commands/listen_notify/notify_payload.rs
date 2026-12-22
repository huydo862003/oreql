use super::*;

#[test]
fn postgres__notify__payload_json__should_parse() {
  assert_tree!(
    PostgresDialect,
    "NOTIFY my_channel, '{\"key\": \"value\"}'",
    r#"(NotifyStatement
  (KeywordNotify "NOTIFY")
  (Whitespace " ")
  (Identifier "my_channel")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'{\"key\": \"value\"}'")))"#
  );
}
