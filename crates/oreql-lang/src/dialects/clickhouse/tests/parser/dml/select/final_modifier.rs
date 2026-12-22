use super::*;

/// SELECT with FINAL table modifier for ReplacingMergeTree
/// FINAL is preserved as KeywordFinal inside TableAliasExpression
#[test]
fn clickhouse__select__final__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT * FROM events FINAL WHERE id = 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "events")
        (Whitespace " ")
        (KeywordFinal "FINAL"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
