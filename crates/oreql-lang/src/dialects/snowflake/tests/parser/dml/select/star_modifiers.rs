use super::*;

/// Snowflake SELECT * REPLACE (expr AS col): redefine a column value within star expansion
#[test]
fn snowflake__select__star_replace__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * REPLACE (amount * 100 AS amount) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SelectReplaceClause
        (StarExpression
          (Whitespace " ")
          (Star "*"))
        (Whitespace " ")
        (KeywordReplace "REPLACE")
        (Whitespace " ")
        (LParen "(")
        (AliasExpression
          (BinaryExpression
            (Identifier "amount")
            (Operator
              (Whitespace " ")
              (Star "*"))
            (NumberLiteral
              (Whitespace " ")
              (Number "100")))
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "amount"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// Snowflake SELECT * RENAME (col AS alias): rename columns in star expansion
#[test]
fn snowflake__select__star_rename__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * RENAME (col AS alias) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SelectRenameClause
        (StarExpression
          (Whitespace " ")
          (Star "*"))
        (Whitespace " ")
        (KeywordRename "RENAME")
        (Whitespace " ")
        (LParen "(")
        (AliasExpression
          (Identifier "col")
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "alias"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// Snowflake SELECT * ILIKE 'pattern': filter columns by name pattern
#[test]
fn snowflake__select__star_ilike__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * ILIKE 'col%' FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (IlikeExpression
        (StarExpression
          (Whitespace " ")
          (Star "*"))
        (Whitespace " ")
        (KeywordIlike "ILIKE")
        (StringLiteral
          (Whitespace " ")
          (String "'col%'")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// Snowflake SELECT * EXCLUDE ... REPLACE ... RENAME ... combined star modifiers
#[test]
fn snowflake__select__star_combined_modifiers__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * EXCLUDE (a) REPLACE (b * 2 AS b) RENAME (c AS d) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SelectRenameClause
        (SelectReplaceClause
          (SelectExceptClause
            (StarExpression
              (Whitespace " ")
              (Star "*"))
            (Whitespace " ")
            (KeywordExclude "EXCLUDE")
            (SelectExceptColumnList
              (Whitespace " ")
              (LParen "(")
              (Identifier "a")
              (RParen ")")))
          (Whitespace " ")
          (KeywordReplace "REPLACE")
          (Whitespace " ")
          (LParen "(")
          (AliasExpression
            (BinaryExpression
              (Identifier "b")
              (Operator
                (Whitespace " ")
                (Star "*"))
              (NumberLiteral
                (Whitespace " ")
                (Number "2")))
            (Whitespace " ")
            (KeywordAs "AS")
            (Whitespace " ")
            (Identifier "b"))
          (RParen ")"))
        (Whitespace " ")
        (KeywordRename "RENAME")
        (Whitespace " ")
        (LParen "(")
        (AliasExpression
          (Identifier "c")
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "d"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
