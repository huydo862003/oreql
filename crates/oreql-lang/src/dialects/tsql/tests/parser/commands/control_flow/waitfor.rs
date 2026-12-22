use super::*;

#[test]
fn tsql__commands__waitfor_delay__should_parse() {
  assert_tree!(
    TsqlDialect,
    "WAITFOR DELAY '00:00:05'",
    r#"(WaitforStatement
  (KeywordWaitfor "WAITFOR")
  (Whitespace " ")
  (Identifier "DELAY")
  (StringLiteral
    (Whitespace " ")
    (String "'00:00:05'")))"#
  );
}
