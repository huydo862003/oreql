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
  (Whitespace " ")
  (KeywordTo "TO")
  (StringLiteral
    (Whitespace " ")
    (String "'/tmp/out.csv'")))"#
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
  (Whitespace " ")
  (KeywordTo "TO")
  (StringLiteral
    (Whitespace " ")
    (String "'/tmp/out.parquet'"))
  (Whitespace " ")
  (LParen "(")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (Identifier "PARQUET")
  (RParen ")"))"#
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
  (Whitespace " ")
  (KeywordFrom "FROM")
  (StringLiteral
    (Whitespace " ")
    (String "'/tmp/data.csv'")))"#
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
  (Whitespace " ")
  (KeywordFrom "FROM")
  (StringLiteral
    (Whitespace " ")
    (String "'/tmp/data.csv'"))
  (Whitespace " ")
  (LParen "(")
  (Identifier "DELIMITER")
  (Whitespace " ")
  (String "','")
  (Comma ",")
  (Whitespace " ")
  (Identifier "HEADER")
  (RParen ")"))"#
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
  (Whitespace " ")
  (KeywordTo "TO")
  (StringLiteral
    (Whitespace " ")
    (String "'/tmp/out.csv'")))"#
  );
}
