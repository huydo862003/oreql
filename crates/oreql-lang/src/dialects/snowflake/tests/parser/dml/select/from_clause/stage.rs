use super::*;

/// Snowflake SELECT $1, $2 FROM @stage: positional column references from stage
#[test]
fn snowflake__select__dollar_positional_from_stage__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT $1, $2 FROM @stage",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (PlaceholderExpression
        (Whitespace " ")
        (SessionParameter "$1"))
      (Comma ",")
      (PlaceholderExpression
        (Whitespace " ")
        (SessionParameter "$2"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (StageExpression
        (Whitespace " ")
        (At "@")
        (KeywordStage "stage")))))"#
  );
}
