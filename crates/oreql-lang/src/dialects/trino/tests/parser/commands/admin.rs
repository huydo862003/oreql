use super::*;

/// Trino EXPLAIN ANALYZE shows actual execution statistics
#[test]
fn trino__explain_analyze__should_parse() {
  assert_tree!(
    TrinoDialect,
    "EXPLAIN ANALYZE SELECT * FROM t",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordAnalyze "ANALYZE")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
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
        (Identifier "t")))))"#
  );
}

/// Trino SHOW STATS FOR t returns table statistics
#[test]
fn trino__show_stats_for__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SHOW STATS FOR t",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "STATS")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// Trino COMMENT ON TABLE sets a table description
#[test]
fn trino__comment_on_table__should_parse() {
  assert_tree!(
    TrinoDialect,
    "COMMENT ON TABLE t IS 'description'",
    r#"(CommentTableStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'description'")))"#
  );
}

/// Trino COMMENT ON COLUMN sets a column description
#[test]
fn trino__comment_on_column__should_parse() {
  assert_tree!(
    TrinoDialect,
    "COMMENT ON COLUMN t.col IS 'description'",
    r#"(CommentColumnStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (DotExpression
    (Whitespace " ")
    (Identifier "t")
    (Dot ".")
    (Identifier "col"))
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'description'")))"#
  );
}

/// Trino EXECUTE stmt USING values runs a prepared statement
#[test]
fn trino__execute_using__should_parse() {
  assert_tree!(
    TrinoDialect,
    "EXECUTE stmt USING 42",
    r#"(ExecuteStatement
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (Identifier "stmt")
  (Whitespace " ")
  (KeywordUsing "USING")
  (NumberLiteral
    (Whitespace " ")
    (Number "42")))"#
  );
}

/// Trino `PREPARE stmt FROM SELECT ...`: named prepared statement
#[test]
fn trino__prepare_from__should_parse() {
  assert_tree!(
    TrinoDialect,
    "PREPARE stmt FROM SELECT * FROM t WHERE id = ?",
    r#"(PrepareStatement
  (KeywordPrepare "PREPARE")
  (Whitespace " ")
  (Identifier "stmt")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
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
    (WhereClause
      (Whitespace " ")
      (KeywordWhere "WHERE")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "id")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (PlaceholderExpression
          (Whitespace " ")
          (Question "?"))))))"#
  );
}

/// Trino `DEALLOCATE PREPARE stmt`: drop a prepared statement
#[test]
fn trino__deallocate_prepare__should_parse() {
  assert_tree!(
    TrinoDialect,
    "DEALLOCATE PREPARE stmt",
    r#"(DeallocateStatement
  (KeywordDeallocate "DEALLOCATE")
  (Whitespace " ")
  (KeywordPrepare "PREPARE")
  (Whitespace " ")
  (Identifier "stmt"))"#
  );
}
