use super::*;

/// BigQuery `BEGIN ... EXCEPTION WHEN ERROR THEN ... END` exception handling
#[test]
fn bigquery__begin_exception__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "BEGIN SELECT 1; EXCEPTION WHEN ERROR THEN SELECT 2; END",
    r#"(CompoundStatement
  (KeywordBegin "BEGIN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
  (Semicolon ";")
  (ExceptionClause
    (Whitespace " ")
    (KeywordException "EXCEPTION")
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (Whitespace " ")
    (KeywordError "ERROR")
    (Whitespace " ")
    (KeywordThen "THEN")
    (SelectStatement
      (SelectClause
        (Whitespace " ")
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (NumberLiteral
            (Whitespace " ")
            (Number "2")))))
    (Semicolon ";"))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

/// BigQuery `EXPORT DATA OPTIONS (uri=...) AS SELECT ...` external data export
#[test]
fn bigquery__export_data__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "EXPORT DATA OPTIONS (uri='gs://bucket/*.csv', format='CSV') AS SELECT * FROM t",
    r#"(ExportStatement
  (KeywordExport "EXPORT")
  (Whitespace " ")
  (KeywordData "DATA")
  (OptionsProperty
    (Whitespace " ")
    (KeywordOptions "OPTIONS")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "uri")
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'gs://bucket/*.csv'")))
      (Comma ",")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "format")
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'CSV'")))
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
        (Identifier "t")))))"#
  );
}

/// BigQuery LOAD DATA INFILE 'path' INTO TABLE t
#[test]
fn bigquery__load_data_infile__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "LOAD DATA INFILE 'gs://bucket/file.csv' INTO TABLE t",
    r#"(LoadStatement
  (KeywordLoad "LOAD")
  (Whitespace " ")
  (KeywordData "DATA")
  (Whitespace " ")
  (KeywordInfile "INFILE")
  (StringLiteral
    (Whitespace " ")
    (String "'gs://bucket/file.csv'"))
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// BigQuery SET var = expr
#[test]
fn bigquery__set__var__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SET x = 1",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "x")
  (Whitespace " ")
  (Eq "=")
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}

/// BigQuery IF cond THEN ... END IF
#[test]
fn bigquery__if__then_end_if__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "IF x > 0 THEN SELECT 1; END IF",
    r#"(IfThenStatement
  (KeywordIf "IF")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (Whitespace " ")
  (KeywordThen "THEN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordIf "IF"))"#
  );
}
