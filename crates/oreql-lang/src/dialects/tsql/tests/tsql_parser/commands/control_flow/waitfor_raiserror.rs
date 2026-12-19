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

#[test]
fn tsql__commands__raiserror__should_parse() {
  assert_tree!(
    TsqlDialect,
    "RAISERROR('msg', 16, 1)",
    r#"(RaiserrorStatement
  (KeywordRaiserror "RAISERROR")
  (LParen "(")
  (StringLiteral
    (String "'msg'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "16"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (RParen ")"))"#
  );
}
