use super::*;

#[test]
fn redshift__create_table__encode_mostly8__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (a SMALLINT ENCODE MOSTLY8)",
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
      (KeywordSmallint "SMALLINT"))
    (EncodeConstraint
      (Whitespace " ")
      (KeywordEncode "ENCODE")
      (Whitespace " ")
      (Identifier "MOSTLY8")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__encode_mostly16__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (a INT ENCODE MOSTLY16)",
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
      (KeywordInt "INT"))
    (EncodeConstraint
      (Whitespace " ")
      (KeywordEncode "ENCODE")
      (Whitespace " ")
      (Identifier "MOSTLY16")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__encode_mostly32__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (a INT ENCODE MOSTLY32)",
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
      (KeywordInt "INT"))
    (EncodeConstraint
      (Whitespace " ")
      (KeywordEncode "ENCODE")
      (Whitespace " ")
      (Identifier "MOSTLY32")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__encode_mostly64__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (a INT ENCODE MOSTLY64)",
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
      (KeywordInt "INT"))
    (EncodeConstraint
      (Whitespace " ")
      (KeywordEncode "ENCODE")
      (Whitespace " ")
      (Identifier "MOSTLY64")))
  (RParen ")"))"#
  );
}
