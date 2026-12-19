use super::*;

#[test]
fn tsql__commands__set_statistics_io_on__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SET STATISTICS IO ON",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordStatistics "STATISTICS")
  (Whitespace " ")
  (Identifier "IO")
  (Whitespace " ")
  (KeywordOn "ON"))"#
  );
}

#[test]
fn tsql__commands__set_statistics_time_on__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SET STATISTICS TIME ON",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordStatistics "STATISTICS")
  (Whitespace " ")
  (KeywordTime "TIME")
  (Whitespace " ")
  (KeywordOn "ON"))"#
  );
}
