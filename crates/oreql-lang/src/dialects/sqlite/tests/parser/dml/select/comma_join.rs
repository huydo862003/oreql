use super::*;

/// SELECT from multiple tables using comma join
#[test]
fn sqlite__select__comma_join__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT a, b FROM t1, t2",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t1"))
    (Comma ",")
    (TableExpression
      (Whitespace " ")
      (Identifier "t2"))))"#
  );
}

#[test]
fn sqlite__select__comma_join__three_tables__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t, s, r",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))
    (Comma ",")
    (TableExpression
      (Whitespace " ")
      (Identifier "s"))
    (Comma ",")
    (TableExpression
      (Whitespace " ")
      (Identifier "r"))))"#
  );
}

/// SQLite SELECT from table-valued function json_each
#[test]
fn sqlite__select__json_each_tvf__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM t, json_each(t.col) AS j",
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
      (Identifier "t"))
    (Comma ",")
    (TableExpression
      (TableAliasExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "json_each")
          (LParen "(")
          (DotExpression
            (Identifier "t")
            (Dot ".")
            (Identifier "col"))
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "j")))))"#
  );
}

/// SQLite SELECT from pragma as table-valued function
#[test]
fn sqlite__select__pragma_table_info__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM pragma_table_info('t')",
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
        (Identifier "pragma_table_info")
        (LParen "(")
        (StringLiteral
          (String "'t'"))
        (RParen ")")))))"#
  );
}

/// SQLite LIMIT offset, count comma-syntax alternative to LIMIT count OFFSET offset
#[test]
fn sqlite__select__limit_offset_comma__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM t LIMIT 10, 20",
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
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "20"))))"#
  );
}
