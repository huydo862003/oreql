use super::*;

/// Snowflake SELECT from table AT (TIMESTAMP => expr): time travel by timestamp
#[test]
fn snowflake__select__time_travel__at_timestamp__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t AT (TIMESTAMP => '2023-01-01')",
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
      (TimeTravelExpression
        (Whitespace " ")
        (Identifier "t")
        (TimeTravelClause
          (Whitespace " ")
          (KeywordAt "AT")
          (Whitespace " ")
          (LParen "(")
          (KeywordTimestamp "TIMESTAMP")
          (Whitespace " ")
          (FatArrow "=>")
          (StringLiteral
            (Whitespace " ")
            (String "'2023-01-01'"))
          (RParen ")"))))))"#
  );
}

/// Snowflake SELECT from table BEFORE (STATEMENT => id): time travel before statement
#[test]
fn snowflake__select__time_travel__before_statement__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t BEFORE (STATEMENT => 'abc123')",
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
      (TimeTravelExpression
        (Whitespace " ")
        (Identifier "t")
        (TimeTravelClause
          (Whitespace " ")
          (KeywordBefore "BEFORE")
          (Whitespace " ")
          (LParen "(")
          (Identifier "STATEMENT")
          (Whitespace " ")
          (FatArrow "=>")
          (StringLiteral
            (Whitespace " ")
            (String "'abc123'"))
          (RParen ")"))))))"#
  );
}

/// Snowflake SELECT from table CHANGES (INFORMATION => DEFAULT) AT (...): change tracking
#[test]
fn snowflake__select__time_travel__changes__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t CHANGES (INFORMATION => DEFAULT) AT (TIMESTAMP => '2023-01-01')",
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
      (TimeTravelExpression
        (TimeTravelExpression
          (Whitespace " ")
          (Identifier "t")
          (TimeTravelClause
            (Whitespace " ")
            (KeywordChanges "CHANGES")
            (Whitespace " ")
            (LParen "(")
            (Identifier "INFORMATION")
            (Whitespace " ")
            (FatArrow "=>")
            (Whitespace " ")
            (KeywordDefault "DEFAULT")
            (RParen ")")))
        (TimeTravelClause
          (Whitespace " ")
          (KeywordAt "AT")
          (Whitespace " ")
          (LParen "(")
          (KeywordTimestamp "TIMESTAMP")
          (Whitespace " ")
          (FatArrow "=>")
          (StringLiteral
            (Whitespace " ")
            (String "'2023-01-01'"))
          (RParen ")"))))))"#
  );
}

/// Snowflake SELECT from table AT (VERSION => n): time travel by version number
#[test]
fn snowflake__select__time_travel__at_version__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t AT (VERSION => 42)",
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
      (TimeTravelExpression
        (Whitespace " ")
        (Identifier "t")
        (TimeTravelClause
          (Whitespace " ")
          (KeywordAt "AT")
          (Whitespace " ")
          (LParen "(")
          (Identifier "VERSION")
          (Whitespace " ")
          (FatArrow "=>")
          (NumberLiteral
            (Whitespace " ")
            (Number "42"))
          (RParen ")"))))))"#
  );
}

/// Snowflake SELECT from table AT (VERSION_TAG => 'tag'): time travel by version tag
#[test]
fn snowflake__select__time_travel__at_version_tag__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t AT (VERSION_TAG => 'my_tag')",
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
      (TimeTravelExpression
        (Whitespace " ")
        (Identifier "t")
        (TimeTravelClause
          (Whitespace " ")
          (KeywordAt "AT")
          (Whitespace " ")
          (LParen "(")
          (Identifier "VERSION_TAG")
          (Whitespace " ")
          (FatArrow "=>")
          (StringLiteral
            (Whitespace " ")
            (String "'my_tag'"))
          (RParen ")"))))))"#
  );
}

/// Snowflake SELECT from table AT (VERSION_REF => 'ref'): time travel by version ref (Iceberg)
#[test]
fn snowflake__select__time_travel__at_version_ref__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t AT (VERSION_REF => 'iceberg_ref')",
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
      (TimeTravelExpression
        (Whitespace " ")
        (Identifier "t")
        (TimeTravelClause
          (Whitespace " ")
          (KeywordAt "AT")
          (Whitespace " ")
          (LParen "(")
          (Identifier "VERSION_REF")
          (Whitespace " ")
          (FatArrow "=>")
          (StringLiteral
            (Whitespace " ")
            (String "'iceberg_ref'"))
          (RParen ")"))))))"#
  );
}

/// Snowflake CHANGES (...) AT (...) END (...): change tracking with range end
#[test]
fn snowflake__select__time_travel__changes_at_end__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t CHANGES (INFORMATION => DEFAULT) AT (TIMESTAMP => '2023-01-01') END (TIMESTAMP => '2023-12-31')",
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
      (TimeTravelExpression
        (TimeTravelExpression
          (TimeTravelExpression
            (Whitespace " ")
            (Identifier "t")
            (TimeTravelClause
              (Whitespace " ")
              (KeywordChanges "CHANGES")
              (Whitespace " ")
              (LParen "(")
              (Identifier "INFORMATION")
              (Whitespace " ")
              (FatArrow "=>")
              (Whitespace " ")
              (KeywordDefault "DEFAULT")
              (RParen ")")))
          (TimeTravelClause
            (Whitespace " ")
            (KeywordAt "AT")
            (Whitespace " ")
            (LParen "(")
            (KeywordTimestamp "TIMESTAMP")
            (Whitespace " ")
            (FatArrow "=>")
            (StringLiteral
              (Whitespace " ")
              (String "'2023-01-01'"))
            (RParen ")")))
        (TimeTravelClause
          (Whitespace " ")
          (KeywordEnd "END")
          (Whitespace " ")
          (LParen "(")
          (KeywordTimestamp "TIMESTAMP")
          (Whitespace " ")
          (FatArrow "=>")
          (StringLiteral
            (Whitespace " ")
            (String "'2023-12-31'"))
          (RParen ")"))))))"#
  );
}

/// Snowflake CHANGES (INFORMATION => APPEND_ONLY) AT (...) - APPEND_ONLY change tracking
#[test]
fn snowflake__select__time_travel__changes_append_only__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t CHANGES (INFORMATION => APPEND_ONLY) AT (TIMESTAMP => '2023-01-01')",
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
      (TimeTravelExpression
        (TimeTravelExpression
          (Whitespace " ")
          (Identifier "t")
          (TimeTravelClause
            (Whitespace " ")
            (KeywordChanges "CHANGES")
            (Whitespace " ")
            (LParen "(")
            (Identifier "INFORMATION")
            (Whitespace " ")
            (FatArrow "=>")
            (Whitespace " ")
            (Identifier "APPEND_ONLY")
            (RParen ")")))
        (TimeTravelClause
          (Whitespace " ")
          (KeywordAt "AT")
          (Whitespace " ")
          (LParen "(")
          (KeywordTimestamp "TIMESTAMP")
          (Whitespace " ")
          (FatArrow "=>")
          (StringLiteral
            (Whitespace " ")
            (String "'2023-01-01'"))
          (RParen ")"))))))"#
  );
}

/// Snowflake CHANGES (...) BEFORE (...) END (...): change tracking with BEFORE + END
#[test]
fn snowflake__select__time_travel__changes_before_end__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM t CHANGES (INFORMATION => DEFAULT) BEFORE (STATEMENT => 'abc') END (TIMESTAMP => '2023-12-31')",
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
      (TimeTravelExpression
        (TimeTravelExpression
          (TimeTravelExpression
            (Whitespace " ")
            (Identifier "t")
            (TimeTravelClause
              (Whitespace " ")
              (KeywordChanges "CHANGES")
              (Whitespace " ")
              (LParen "(")
              (Identifier "INFORMATION")
              (Whitespace " ")
              (FatArrow "=>")
              (Whitespace " ")
              (KeywordDefault "DEFAULT")
              (RParen ")")))
          (TimeTravelClause
            (Whitespace " ")
            (KeywordBefore "BEFORE")
            (Whitespace " ")
            (LParen "(")
            (Identifier "STATEMENT")
            (Whitespace " ")
            (FatArrow "=>")
            (StringLiteral
              (Whitespace " ")
              (String "'abc'"))
            (RParen ")")))
        (TimeTravelClause
          (Whitespace " ")
          (KeywordEnd "END")
          (Whitespace " ")
          (LParen "(")
          (KeywordTimestamp "TIMESTAMP")
          (Whitespace " ")
          (FatArrow "=>")
          (StringLiteral
            (Whitespace " ")
            (String "'2023-12-31'"))
          (RParen ")"))))))"#
  );
}
