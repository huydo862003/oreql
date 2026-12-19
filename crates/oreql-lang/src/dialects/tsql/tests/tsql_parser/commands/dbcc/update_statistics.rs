use super::*;

#[test]
fn tsql__commands__update_statistics__should_parse() {
  assert_tree!(
    TsqlDialect,
    "UPDATE STATISTICS dbo.t ix_t WITH FULLSCAN",
    r#"(UpdateStatisticsStatement
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (KeywordStatistics "STATISTICS")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (Identifier "ix_t")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (Identifier "FULLSCAN")))"#
  );
}
