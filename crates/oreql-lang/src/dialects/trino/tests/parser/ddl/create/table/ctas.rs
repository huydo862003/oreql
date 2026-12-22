use super::*;

/// Trino basic CTAS: `CREATE TABLE t AS SELECT * FROM s`
#[test]
fn trino__ddl__ctas__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t AS SELECT * FROM s",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAs "AS")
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
        (Identifier "s")))))"#
  );
}

/// Trino CTAS with NO DATA: `CREATE TABLE t AS SELECT * FROM s WITH NO DATA`
#[test]
fn trino__ddl__ctas_with_no_data__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t AS SELECT * FROM s WITH NO DATA",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAs "AS")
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
        (Identifier "s"))))
  (WithDataClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordNo "NO")
    (Whitespace " ")
    (KeywordData "DATA")))"#
  );
}

/// Trino CTAS with multi-property WITH clause
#[test]
fn trino__ddl__ctas_with_multi_properties__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t WITH (format = 'PARQUET', partitioned_by = ARRAY['ds']) AS SELECT * FROM s",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "format")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (StringLiteral
          (Whitespace " ")
          (String "'PARQUET'")))
      (Comma ",")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "partitioned_by")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (ArrayExpression
          (Whitespace " ")
          (KeywordArray "ARRAY")
          (LBracket "[")
          (StringLiteral
            (String "'ds'"))
          (RBracket "]")))
      (RParen ")")))
  (Whitespace " ")
  (KeywordAs "AS")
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
        (Identifier "s")))))"#
  );
}
