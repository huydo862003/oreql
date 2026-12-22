use super::*;

/// BigQuery RANGE<DATE> column type (2023+)
#[test]
fn bigquery__create_table__range_date_col__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t (a RANGE<DATE>)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordRange "RANGE")
      (Lt "<")
      (DataType
        (KeywordDate "DATE"))
      (Gt ">")))
  (RParen ")"))"#
  );
}

/// BigQuery RANGE<DATETIME> column type (2023+)
#[test]
fn bigquery__create_table__range_datetime_col__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t (a RANGE<DATETIME>)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordRange "RANGE")
      (Lt "<")
      (DataType
        (KeywordDatetime "DATETIME"))
      (Gt ">")))
  (RParen ")"))"#
  );
}

/// BigQuery RANGE<TIMESTAMP> column type (2023+)
#[test]
fn bigquery__create_table__range_timestamp_col__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t (a RANGE<TIMESTAMP>)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordRange "RANGE")
      (Lt "<")
      (DataType
        (KeywordTimestamp "TIMESTAMP"))
      (Gt ">")))
  (RParen ")"))"#
  );
}

/// BigQuery GRAPH_ELEMENT<T> column type
#[test]
fn bigquery__create_table__graph_element_col__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t (a GRAPH_ELEMENT<T>)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordGraphElement "GRAPH_ELEMENT")
      (Lt "<")
      (DataType
        (Identifier "T"))
      (Gt ">")))
  (RParen ")"))"#
  );
}

/// BigQuery GRAPH_PATH<NODE, EDGE> column type
#[test]
fn bigquery__create_table__graph_path_col__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t (a GRAPH_PATH<NODE, EDGE>)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordGraphPath "GRAPH_PATH")
      (Lt "<")
      (DataType
        (Identifier "NODE"))
      (Comma ",")
      (DataType
        (Whitespace " ")
        (Identifier "EDGE"))
      (Gt ">")))
  (RParen ")"))"#
  );
}

/// BigQuery MEASURE aggregate calculation type: parses as plain Identifier (no keyword support)
#[test]
fn bigquery__create_table__measure_type__parses_as_identifier() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t (a MEASURE)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (Identifier "MEASURE")))
  (RParen ")"))"#
  );
}
