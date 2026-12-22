use super::*;

/// FOR JSON PATH INCLUDE_NULL_VALUES includes null columns
#[test]
fn tsql__select__for_json_path_include_nulls__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT id FROM t FOR JSON PATH, INCLUDE_NULL_VALUES",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (ForJsonClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordJson "JSON")
    (Whitespace " ")
    (KeywordPath "PATH")
    (Comma ",")
    (Whitespace " ")
    (Identifier "INCLUDE_NULL_VALUES")))"#
  );
}
