use super::*;

#[test]
fn duckdb__copy__to_file__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COPY t TO '/tmp/out.csv'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordTo "TO")
    (StringLiteral
      (Whitespace " ")
      (String "'/tmp/out.csv'"))))"#
  );
}

#[test]
fn duckdb__copy__to_file_with_format__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COPY t TO '/tmp/out.parquet' (FORMAT PARQUET)",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordTo "TO")
    (StringLiteral
      (Whitespace " ")
      (String "'/tmp/out.parquet'")))
  (CopyOptionsClause
    (Whitespace " ")
    (LParen "(")
    (KeywordFormat "FORMAT")
    (Whitespace " ")
    (Identifier "PARQUET")
    (RParen ")")))"#
  );
}

#[test]
fn duckdb__copy__from_file__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COPY t FROM '/tmp/data.csv'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (StringLiteral
      (Whitespace " ")
      (String "'/tmp/data.csv'"))))"#
  );
}

#[test]
fn duckdb__copy__from_file_with_options__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COPY t FROM '/tmp/data.csv' (DELIMITER ',', HEADER)",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (StringLiteral
      (Whitespace " ")
      (String "'/tmp/data.csv'")))
  (CopyOptionsClause
    (Whitespace " ")
    (LParen "(")
    (Identifier "DELIMITER")
    (Whitespace " ")
    (String "','")
    (Comma ",")
    (Whitespace " ")
    (Identifier "HEADER")
    (RParen ")")))"#
  );
}

#[test]
fn duckdb__copy__select_to_file__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COPY (SELECT id, name FROM t) TO '/tmp/out.csv'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (SubqueryExpression
    (Whitespace " ")
    (LParen "(")
    (SelectStatement
      (SelectClause
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (Whitespace " ")
          (Identifier "id")
          (Comma ",")
          (Whitespace " ")
          (Identifier "name")))
      (FromClause
        (Whitespace " ")
        (KeywordFrom "FROM")
        (TableExpression
          (Whitespace " ")
          (Identifier "t"))))
    (RParen ")"))
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordTo "TO")
    (StringLiteral
      (Whitespace " ")
      (String "'/tmp/out.csv'"))))"#
  );
}

/// DuckDB COPY tbl FROM 'file.csv' WITH options
#[test]
fn duckdb__copy__from_csv_with_header_delimiter__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COPY tbl FROM 'file.csv' (HEADER, DELIMITER '|')",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "tbl")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (StringLiteral
      (Whitespace " ")
      (String "'file.csv'")))
  (CopyOptionsClause
    (Whitespace " ")
    (LParen "(")
    (Identifier "HEADER")
    (Comma ",")
    (Whitespace " ")
    (Identifier "DELIMITER")
    (Whitespace " ")
    (String "'|'")
    (RParen ")")))"#
  );
}

/// DuckDB COPY tbl TO 'out.csv.gz' WITH COMPRESSION option
#[test]
fn duckdb__copy__to_file_compressed__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COPY tbl TO 'out.csv.gz' (COMPRESSION gzip, HEADER true)",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "tbl")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordTo "TO")
    (StringLiteral
      (Whitespace " ")
      (String "'out.csv.gz'")))
  (CopyOptionsClause
    (Whitespace " ")
    (LParen "(")
    (Identifier "COMPRESSION")
    (Whitespace " ")
    (Identifier "gzip")
    (Comma ",")
    (Whitespace " ")
    (Identifier "HEADER")
    (Whitespace " ")
    (KeywordTrue "true")
    (RParen ")")))"#
  );
}

/// DuckDB COPY FROM DATABASE src TO dst
#[test]
fn duckdb__copy__from_database__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COPY FROM DATABASE src TO dst",
    r#"(ErrorNode
  (Whitespace " ")
  (Identifier "src")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "dst"))"#
  );
}

/// DuckDB COPY TO with various options (DATEFORMAT, ROW_GROUP_SIZE)
#[test]
fn duckdb__copy__to_with_extra_options__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COPY tbl TO 'out.csv' (DATEFORMAT '%Y-%m-%d')",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "tbl")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordTo "TO")
    (StringLiteral
      (Whitespace " ")
      (String "'out.csv'")))
  (CopyOptionsClause
    (Whitespace " ")
    (LParen "(")
    (Identifier "DATEFORMAT")
    (Whitespace " ")
    (String "'%Y-%m-%d'")
    (RParen ")")))"#
  );
  assert_tree!(
    DuckdbDialect,
    "COPY tbl TO 'out.parquet' (ROW_GROUP_SIZE 50000)",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "tbl")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordTo "TO")
    (StringLiteral
      (Whitespace " ")
      (String "'out.parquet'")))
  (CopyOptionsClause
    (Whitespace " ")
    (LParen "(")
    (Identifier "ROW_GROUP_SIZE")
    (Whitespace " ")
    (Number "50000")
    (RParen ")")))"#
  );
}

/// DuckDB COPY TO with NULLSTR option
#[test]
fn duckdb__copy__to_with_nullstr__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COPY tbl TO 'out.csv' (NULLSTR 'NA')",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "tbl")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordTo "TO")
    (StringLiteral
      (Whitespace " ")
      (String "'out.csv'")))
  (CopyOptionsClause
    (Whitespace " ")
    (LParen "(")
    (Identifier "NULLSTR")
    (Whitespace " ")
    (String "'NA'")
    (RParen ")")))"#
  );
}

/// DuckDB COPY TO with WRITE_BLOOM_FILTER option
#[test]
fn duckdb__copy__to_write_bloom_filter__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COPY tbl TO 'out.parquet' (WRITE_BLOOM_FILTER true)",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "tbl")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordTo "TO")
    (StringLiteral
      (Whitespace " ")
      (String "'out.parquet'")))
  (CopyOptionsClause
    (Whitespace " ")
    (LParen "(")
    (Identifier "WRITE_BLOOM_FILTER")
    (Whitespace " ")
    (KeywordTrue "true")
    (RParen ")")))"#
  );
}

/// DuckDB COPY TO with PARQUET_VERSION option
#[test]
fn duckdb__copy__to_parquet_version__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COPY tbl TO 'out.parquet' (PARQUET_VERSION 'V2')",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "tbl")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordTo "TO")
    (StringLiteral
      (Whitespace " ")
      (String "'out.parquet'")))
  (CopyOptionsClause
    (Whitespace " ")
    (LParen "(")
    (Identifier "PARQUET_VERSION")
    (Whitespace " ")
    (String "'V2'")
    (RParen ")")))"#
  );
}

/// DuckDB COPY TO with PER_THREAD_OUTPUT option
#[test]
fn duckdb__copy__to_per_thread_output__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COPY tbl TO 'dir/' (PER_THREAD_OUTPUT true)",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "tbl")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordTo "TO")
    (StringLiteral
      (Whitespace " ")
      (String "'dir/'")))
  (CopyOptionsClause
    (Whitespace " ")
    (LParen "(")
    (Identifier "PER_THREAD_OUTPUT")
    (Whitespace " ")
    (KeywordTrue "true")
    (RParen ")")))"#
  );
}
/// DuckDB COPY TO with PARTITION_BY option
#[test]
fn duckdb__copy__to_partition_by__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COPY tbl TO 'dir/' (PARTITION_BY col)",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "tbl")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordTo "TO")
    (StringLiteral
      (Whitespace " ")
      (String "'dir/'")))
  (CopyOptionsClause
    (Whitespace " ")
    (LParen "(")
    (Identifier "PARTITION_BY")
    (Whitespace " ")
    (Identifier "col")
    (RParen ")")))"#
  );
}

/// DuckDB COPY TO with FILE_SIZE_BYTES option
#[test]
fn duckdb__copy__to_file_size_bytes__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COPY tbl TO 'dir/' (FILE_SIZE_BYTES 1000000)",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "tbl")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordTo "TO")
    (StringLiteral
      (Whitespace " ")
      (String "'dir/'")))
  (CopyOptionsClause
    (Whitespace " ")
    (LParen "(")
    (Identifier "FILE_SIZE_BYTES")
    (Whitespace " ")
    (Number "1000000")
    (RParen ")")))"#
  );
}

/// DuckDB COPY TO with FILENAME_PATTERN option
#[test]
fn duckdb__copy__to_filename_pattern__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COPY tbl TO 'dir/' (FILENAME_PATTERN '{i}')",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "tbl")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordTo "TO")
    (StringLiteral
      (Whitespace " ")
      (String "'dir/'")))
  (CopyOptionsClause
    (Whitespace " ")
    (LParen "(")
    (Identifier "FILENAME_PATTERN")
    (Whitespace " ")
    (String "'{i}'")
    (RParen ")")))"#
  );
}

/// DuckDB COPY TO with FORCE_QUOTE option
#[test]
fn duckdb__copy__force_quote__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COPY tbl TO 'out.csv' (FORCE_QUOTE [col1, col2])",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "tbl")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordTo "TO")
    (StringLiteral
      (Whitespace " ")
      (String "'out.csv'")))
  (CopyOptionsClause
    (Whitespace " ")
    (LParen "(")
    (Identifier "FORCE_QUOTE")
    (Whitespace " ")
    (LBracket "[")
    (Identifier "col1")
    (Comma ",")
    (Whitespace " ")
    (Identifier "col2")
    (RBracket "]")
    (RParen ")")))"#
  );
}

/// DuckDB COPY TO with FIELD_IDS option (Parquet field IDs)
#[test]
fn duckdb__copy__field_ids__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COPY tbl TO 'out.parquet' (FIELD_IDS {col: 42})",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "tbl")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordTo "TO")
    (StringLiteral
      (Whitespace " ")
      (String "'out.parquet'")))
  (CopyOptionsClause
    (Whitespace " ")
    (LParen "(")
    (Identifier "FIELD_IDS")
    (Whitespace " ")
    (LBrace "{")
    (Identifier "col")
    (Colon ":")
    (Whitespace " ")
    (Number "42")
    (RBrace "}")
    (RParen ")")))"#
  );
}
