use super::*;

/// Databricks SELECT from Delta table VERSION AS OF n (time travel by version)
#[test]
fn databricks__select__time_travel__version_as_of__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT * FROM t VERSION AS OF 5",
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
          (KeywordVersion "VERSION")
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (KeywordOf "OF")
          (NumberLiteral
            (Whitespace " ")
            (Number "5")))))))"#
  );
}

/// Databricks SELECT from Delta table @version (time travel @ syntax)
#[test]
fn databricks__select__time_travel__at_sign__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT * FROM t@v1234",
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
          (At "@")
          (Identifier "v1234"))))))"#
  );
}

/// Databricks MATCH_RECOGNIZE pattern matching
#[test]
fn databricks__select__match_recognize__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT * FROM t MATCH_RECOGNIZE (PARTITION BY id ORDER BY ts MEASURES a.val AS v PATTERN (A B+) DEFINE A AS val > 0, B AS val > 0)",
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
      (MatchRecognizeExpression
        (Whitespace " ")
        (Identifier "t")
        (Whitespace " ")
        (KeywordMatchRecognize "MATCH_RECOGNIZE")
        (Whitespace " ")
        (LParen "(")
        (KeywordPartitionBy "PARTITION BY")
        (Whitespace " ")
        (Identifier "id")
        (Whitespace " ")
        (KeywordOrderBy "ORDER BY")
        (Whitespace " ")
        (Identifier "ts")
        (Whitespace " ")
        (Identifier "MEASURES")
        (Whitespace " ")
        (Identifier "a")
        (Dot ".")
        (Identifier "val")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "v")
        (Whitespace " ")
        (Identifier "PATTERN")
        (Whitespace " ")
        (LParen "(")
        (Identifier "A")
        (Whitespace " ")
        (Identifier "B")
        (Plus "+")
        (RParen ")")
        (Whitespace " ")
        (Identifier "DEFINE")
        (Whitespace " ")
        (Identifier "A")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "val")
        (Whitespace " ")
        (Gt ">")
        (Whitespace " ")
        (Number "0")
        (Comma ",")
        (Whitespace " ")
        (Identifier "B")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "val")
        (Whitespace " ")
        (Gt ">")
        (Whitespace " ")
        (Number "0")
        (RParen ")")))))"#
  );
}

/// Databricks SELECT OFFSET without LIMIT
#[test]
fn databricks__select__offset_without_limit__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT * FROM t OFFSET 5",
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
  (OffsetClause
    (Whitespace " ")
    (KeywordOffset "OFFSET")
    (NumberLiteral
      (Whitespace " ")
      (Number "5"))))"#
  );
}

/// Databricks BIN BY time series bucketing
#[test]
fn databricks__select__bin_by__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT * FROM t BIN BY time_col BUCKETS 10",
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
  (BinByClause
    (Whitespace " ")
    (KeywordBinBy "BIN BY")
    (Whitespace " ")
    (Identifier "time_col")
    (Whitespace " ")
    (KeywordBuckets "BUCKETS")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))))"#
  );
}

/// Databricks SELECT from Delta table AS OF TIMESTAMP expr (time travel by timestamp)
#[test]
fn databricks__select__time_travel__as_of_timestamp__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT * FROM t AS OF TIMESTAMP '2023-01-01'",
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
          (KeywordAs "AS")
          (Whitespace " ")
          (KeywordOf "OF")
          (Whitespace " ")
          (KeywordTimestamp "TIMESTAMP")
          (StringLiteral
            (Whitespace " ")
            (String "'2023-01-01'")))))))"#
  );
}
