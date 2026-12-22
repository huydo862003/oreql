use super::*;

#[test]
fn tsql__commands__create_event_notification__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE EVENT NOTIFICATION en1 ON SERVER FOR AUDIT_LOGIN TO SERVICE 's1', 'current database'",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordEvent "EVENT")
  (Whitespace " ")
  (Identifier "NOTIFICATION")
  (Whitespace " ")
  (Identifier "en1")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordServer "SERVER")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "AUDIT_LOGIN")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (KeywordService "SERVICE")
  (StringLiteral
    (Whitespace " ")
    (String "'s1'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'current database'")))"#
  );
}
