use super::*;

#[test]
fn tsql__commands__dbcc_freeproccache__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DBCC FREEPROCCACHE",
    r#"(DbccStatement
  (KeywordDbcc "DBCC")
  (Whitespace " ")
  (Identifier "FREEPROCCACHE"))"#
  );
}

#[test]
fn tsql__commands__dbcc_dropcleanbuffers__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DBCC DROPCLEANBUFFERS",
    r#"(DbccStatement
  (KeywordDbcc "DBCC")
  (Whitespace " ")
  (Identifier "DROPCLEANBUFFERS"))"#
  );
}
