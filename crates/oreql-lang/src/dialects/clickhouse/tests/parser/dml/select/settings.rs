use super::*;

/// SELECT with SETTINGS clause
#[test]
fn clickhouse__select__settings__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT * FROM t SETTINGS max_threads = 2",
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
  (SettingsClause
    (Whitespace " ")
    (KeywordSettings "SETTINGS")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "max_threads")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "2")))))"#
  );
}

/// ClickHouse LIMIT offset,count form (5,10 = skip 5, take 10)
#[test]
fn clickhouse__select__limit_offset_comma_count__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT a FROM t LIMIT 5, 10",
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
      (Identifier "t")))
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "5"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))))"#
  );
}

/// ClickHouse SELECT GROUP BY GROUPING SETS
#[test]
fn clickhouse__select__group_by_grouping_sets__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT a, SUM(b) FROM t GROUP BY GROUPING SETS ((a), ())",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "SUM")
        (LParen "(")
        (Identifier "b")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (GroupingSets
      (Whitespace " ")
      (KeywordGroupingSets "GROUPING SETS")
      (Whitespace " ")
      (LParen "(")
      (ParenExpression
        (LParen "(")
        (Identifier "a")
        (RParen ")"))
      (Comma ",")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (RParen ")"))
      (RParen ")"))))"#
  );
}

/// ClickHouse SELECT DISTINCT ON (col)
#[test]
fn clickhouse__select__distinct_on__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT DISTINCT ON (col) a FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SetQuantifier
      (Whitespace " ")
      (KeywordDistinct "DISTINCT")
      (Whitespace " ")
      (KeywordOn "ON")
      (Whitespace " ")
      (LParen "(")
      (Identifier "col")
      (RParen ")"))
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// ClickHouse SELECT COLUMNS('regexp') - COLUMNS with regex pattern
#[test]
fn clickhouse__select__columns_regexp__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT COLUMNS('a.*') FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "COLUMNS")
        (LParen "(")
        (StringLiteral
          (String "'a.*'"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// ClickHouse ORDER BY col WITH FILL
#[test]
fn clickhouse__select__order_by_with_fill__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT a FROM t ORDER BY a WITH FILL FROM 1 TO 10 STEP 1",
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
      (Identifier "t")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "a"))
    (WithFillClause
      (Whitespace " ")
      (KeywordWith "WITH")
      (Whitespace " ")
      (KeywordFill "FILL")
      (Whitespace " ")
      (KeywordFrom "FROM")
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))
      (Whitespace " ")
      (KeywordTo "TO")
      (NumberLiteral
        (Whitespace " ")
        (Number "10"))
      (Whitespace " ")
      (KeywordStep "STEP")
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/// ClickHouse SELECT ... INTO OUTFILE 'file'
#[test]
fn clickhouse__select__into_outfile__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT a FROM t INTO OUTFILE 'file.csv'",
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
      (Identifier "t")))
  (OutfileClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (KeywordOutfile "OUTFILE")
    (Whitespace " ")
    (String "'file.csv'")))"#
  );
}

/// ClickHouse SELECT LIMIT n WITH TIES
#[test]
fn clickhouse__select__limit_with_ties__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT a FROM t ORDER BY a LIMIT 10 WITH TIES",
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
      (Identifier "t")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "a")))
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordTies "TIES")))"#
  );
}

/// ClickHouse RANGE BETWEEN INTERVAL frame
#[test]
fn clickhouse__select__window_range_interval_frame__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT sum(val) OVER (ORDER BY ts RANGE BETWEEN INTERVAL 1 MONTH PRECEDING AND CURRENT ROW) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "sum")
          (LParen "(")
          (Identifier "val")
          (RParen ")"))
        (Whitespace " ")
        (KeywordOver "OVER")
        (WindowSpecification
          (Whitespace " ")
          (LParen "(")
          (OrderByClause
            (KeywordOrderBy "ORDER BY")
            (OrderedExpression
              (Whitespace " ")
              (Identifier "ts")))
          (WindowFrame
            (Whitespace " ")
            (KeywordRange "RANGE")
            (Whitespace " ")
            (KeywordBetween "BETWEEN")
            (WindowFrameBound
              (IntervalLiteral
                (Whitespace " ")
                (KeywordInterval "INTERVAL")
                (NumberLiteral
                  (Whitespace " ")
                  (Number "1"))
                (Whitespace " ")
                (Identifier "MONTH"))
              (Whitespace " ")
              (KeywordPreceding "PRECEDING"))
            (Whitespace " ")
            (KeywordAnd "AND")
            (WindowFrameBound
              (Whitespace " ")
              (KeywordCurrentRow "CURRENT ROW")))
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
