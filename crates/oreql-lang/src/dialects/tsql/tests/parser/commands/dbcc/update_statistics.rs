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
  (DotExpression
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

#[test]
fn tsql__commands__dbcc__update_statistics__with_where__should_parse() {
  assert_tree!(
    TsqlDialect,
    "UPDATE STATISTICS dbo.t ix_t WITH FULLSCAN WHERE id > 0",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordWhere "WHERE")
  (Whitespace " ")
  (Identifier "id")
  (Whitespace " ")
  (Gt ">")
  (Whitespace " ")
  (Number "0"))"#
  );
}

#[test]
fn tsql__commands__dbcc__update_statistics__schema_qualified__should_parse() {
  assert_tree!(
    TsqlDialect,
    "UPDATE STATISTICS sales.orders WITH ROWCOUNT = 1000",
    r#"(UpdateStatisticsStatement
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (KeywordStatistics "STATISTICS")
  (DotExpression
    (Whitespace " ")
    (Identifier "sales")
    (Dot ".")
    (Identifier "orders"))
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "ROWCOUNT")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1000")))))"#
  );
}
