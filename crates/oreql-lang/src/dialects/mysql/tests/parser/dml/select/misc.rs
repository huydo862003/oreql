use super::*;

/// MySQL SELECT ... FOR UPDATE WAIT n (MariaDB)
#[test]
fn mysql__select__for_update_wait__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT * FROM t FOR UPDATE WAIT 5",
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
      (Whitespace " ")
      (Identifier "t")))
  (ForUpdateClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (Whitespace " ")
    (KeywordWait "WAIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "5"))))"#
  );
}

/// MySQL SELECT with JOIN_PREFIX optimizer hint (parsed as BlockComment)
#[test]
fn mysql__select__join_prefix_hint__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT /*+ JOIN_PREFIX(t1) JOIN_ORDER(t2, t3) */ * FROM t1 JOIN t2 JOIN t3",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (BlockComment "/*+ JOIN_PREFIX(t1) JOIN_ORDER(t2, t3) */")
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (JoinExpression
        (TableExpression
          (Whitespace " ")
          (Identifier "t1"))
        (Whitespace " ")
        (KeywordJoin "JOIN")
        (TableExpression
          (Whitespace " ")
          (Identifier "t2")))
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "t3")))))"#
  );
}

/// MySQL `JSON_TABLE(json_col, '$' COLUMNS (...))` JSON table function
///
/// Parses correctly as JsonTableExpression with column definitions
#[test]
fn mysql__select__json_table_basic__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT * FROM JSON_TABLE('[1,2]', '$[*]' COLUMNS (val INT PATH '$')) AS jt",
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
        (JsonTableExpression
          (Whitespace " ")
          (KeywordJsonTable "JSON_TABLE")
          (LParen "(")
          (StringLiteral
            (String "'[1,2]'"))
          (Comma ",")
          (StringLiteral
            (Whitespace " ")
            (String "'$[*]'"))
          (Whitespace " ")
          (KeywordColumns "COLUMNS")
          (Whitespace " ")
          (LParen "(")
          (ColumnDefinition
            (Identifier "val")
            (DataType
              (Whitespace " ")
              (KeywordInt "INT"))
            (Whitespace " ")
            (KeywordPath "PATH")
            (StringLiteral
              (Whitespace " ")
              (String "'$'")))
          (RParen ")")
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "jt")))))"#
  );
}
