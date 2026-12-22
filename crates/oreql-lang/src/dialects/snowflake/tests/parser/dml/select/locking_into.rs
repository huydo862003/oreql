use super::*;

/// Snowflake SELECT ... INTO :var (session variable assignment)
/// Note: INTO :var is not yet fully supported: colon-prefixed variable is parsed as ErrorNode
#[test]
fn snowflake__select__into_var__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT id INTO :myvar FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableExpression))
  (ErrorNode
    (Whitespace " ")
    (Colon ":")
    (Identifier "myvar")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "t")))"#
  );
}

/// Snowflake SELECT * FROM SEMANTIC_VIEW(view_name)
#[test]
fn snowflake__select__semantic_view__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM SEMANTIC_VIEW(my_view)",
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
      (CallExpression
        (Whitespace " ")
        (Identifier "SEMANTIC_VIEW")
        (LParen "(")
        (Identifier "my_view")
        (RParen ")")))))"#
  );
}

/// Snowflake SELECT ... RESAMPLE EVERY n UNIT (time-series gap filling)
/// Note: RESAMPLE is not yet supported: treated as a table alias with ErrorNode for remainder
#[test]
fn snowflake__select__resample__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT ts, value FROM t RESAMPLE EVERY 1 HOUR",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "ts")
      (Comma ",")
      (Whitespace " ")
      (Identifier "value")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "t")
        (Whitespace " ")
        (Identifier "RESAMPLE"))))
  (ErrorNode
    (Whitespace " ")
    (Identifier "EVERY")
    (Whitespace " ")
    (Number "1")
    (Whitespace " ")
    (Identifier "HOUR")))"#
  );
}

/// Snowflake SELECT ... FOR UPDATE (locking clause)
#[test]
fn snowflake__select__for_update__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT id FROM t FOR UPDATE",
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
  (ForUpdateClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordUpdate "UPDATE")))"#
  );
}
