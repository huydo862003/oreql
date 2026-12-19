use super::*;

#[test]
fn tsql__commands__kill_query_notification_all__should_parse() {
  assert_tree!(
    TsqlDialect,
    "KILL QUERY NOTIFICATION SUBSCRIPTION ALL",
    r#"(KillStatement
  (KeywordKill "KILL")
  (Whitespace " ")
  (KeywordQuery "QUERY")
  (Whitespace " ")
  (Identifier "NOTIFICATION")
  (Whitespace " ")
  (Identifier "SUBSCRIPTION")
  (Whitespace " ")
  (KeywordAll "ALL"))"#
  );
}

#[test]
fn tsql__commands__kill_stats_job__should_parse() {
  assert_tree!(
    TsqlDialect,
    "KILL STATS JOB 42",
    r#"(KillStatement
  (KeywordKill "KILL")
  (Whitespace " ")
  (Identifier "STATS")
  (Whitespace " ")
  (Identifier "JOB")
  (NumberLiteral
    (Whitespace " ")
    (Number "42")))"#
  );
}
