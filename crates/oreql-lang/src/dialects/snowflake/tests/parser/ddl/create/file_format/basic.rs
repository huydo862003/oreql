use super::*;

/// Snowflake `CREATE FILE FORMAT my_ff TYPE = CSV FIELD_DELIMITER = ','`
#[test]
fn snowflake__ddl__create_file_format__csv_basic__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE FILE FORMAT my_ff TYPE = CSV FIELD_DELIMITER = ','",
    r#"(CreateFileFormatStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFile "FILE")
  (Whitespace " ")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (Identifier "my_ff")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "CSV")
  (Whitespace " ")
  (Identifier "FIELD_DELIMITER")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (String "','"))"#
  );
}

/// Snowflake `CREATE FILE FORMAT IF NOT EXISTS f TYPE = CSV ...`
#[test]
fn snowflake__ddl__create_file_format__csv__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE FILE FORMAT IF NOT EXISTS f TYPE = CSV FIELD_DELIMITER = ',' SKIP_HEADER = 1",
    r#"(CreateFileFormatStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFile "FILE")
  (Whitespace " ")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (KeywordIf "IF")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordExists "EXISTS")
  (Whitespace " ")
  (Identifier "f")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "CSV")
  (Whitespace " ")
  (Identifier "FIELD_DELIMITER")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (String "','")
  (Whitespace " ")
  (Identifier "SKIP_HEADER")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Number "1"))"#
  );
}

/// Snowflake `CREATE OR REPLACE FILE FORMAT f TYPE = CSV`
#[test]
fn snowflake__ddl__create_file_format__or_replace_csv__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE OR REPLACE FILE FORMAT f TYPE = CSV",
    r#"(CreateFileFormatStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordFile "FILE")
  (Whitespace " ")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (Identifier "f")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "CSV"))"#
  );
}

/// Snowflake `CREATE FILE FORMAT f TYPE = JSON STRIP_OUTER_ARRAY = TRUE`
#[test]
fn snowflake__ddl__create_file_format__json__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE FILE FORMAT f TYPE = JSON STRIP_OUTER_ARRAY = TRUE",
    r#"(CreateFileFormatStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFile "FILE")
  (Whitespace " ")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (Identifier "f")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "JSON")
  (Whitespace " ")
  (Identifier "STRIP_OUTER_ARRAY")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (KeywordTrue "TRUE"))"#
  );
}

/// Snowflake `CREATE FILE FORMAT f TYPE = PARQUET SNAPPY_COMPRESSION = TRUE`
#[test]
fn snowflake__ddl__create_file_format__parquet__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE FILE FORMAT f TYPE = PARQUET SNAPPY_COMPRESSION = TRUE",
    r#"(CreateFileFormatStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFile "FILE")
  (Whitespace " ")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (Identifier "f")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "PARQUET")
  (Whitespace " ")
  (Identifier "SNAPPY_COMPRESSION")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (KeywordTrue "TRUE"))"#
  );
}

/// Snowflake `CREATE FILE FORMAT f TYPE = AVRO`
#[test]
fn snowflake__ddl__create_file_format__avro__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE FILE FORMAT f TYPE = AVRO",
    r#"(CreateFileFormatStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFile "FILE")
  (Whitespace " ")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (Identifier "f")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "AVRO"))"#
  );
}

/// Snowflake `CREATE FILE FORMAT f TYPE = ORC`
#[test]
fn snowflake__ddl__create_file_format__orc__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE FILE FORMAT f TYPE = ORC",
    r#"(CreateFileFormatStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFile "FILE")
  (Whitespace " ")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (Identifier "f")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "ORC"))"#
  );
}

/// Snowflake `CREATE FILE FORMAT f TYPE = XML`
#[test]
fn snowflake__ddl__create_file_format__xml__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE FILE FORMAT f TYPE = XML",
    r#"(CreateFileFormatStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFile "FILE")
  (Whitespace " ")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (Identifier "f")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "XML"))"#
  );
}
