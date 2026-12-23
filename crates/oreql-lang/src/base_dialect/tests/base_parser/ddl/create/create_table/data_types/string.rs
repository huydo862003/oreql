use super::*;

#[test]
fn base__create_table__char_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (code CHAR(10))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "code")
    (DataType
      (Whitespace " ")
      (KeywordChar "CHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// VARCHAR(n) column type - ISO SQL E021-02
#[test]
fn base__create_table__varchar_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (name VARCHAR(255))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "255"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// DATE column type - ISO SQL F051-01
#[test]
fn base__create_table__json_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (payload JSON)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "payload")
    (DataType
      (Whitespace " ")
      (KeywordJson "JSON")))
  (RParen ")"))"#
  );
}

/// BOOLEAN column type
#[test]
fn base__create_table__boolean_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (flag BOOLEAN)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "flag")
    (DataType
      (Whitespace " ")
      (KeywordBoolean "BOOLEAN")))
  (RParen ")"))"#
  );
}

/// TIMESTAMP column type (WITH TIME ZONE is dialect-specific)
#[test]
fn base__create_table__clob_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (content CLOB)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "content")
    (DataType
      (Whitespace " ")
      (KeywordClob "CLOB")))
  (RParen ")"))"#
  );
}

/// BLOB column type - ISO SQL T049 large object type
#[test]
fn base__create_table__text_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (note TEXT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "note")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (RParen ")"))"#
  );
}

/// DECFLOAT column type - ISO SQL 2003+ decimal floating point
#[test]
fn base__create_table__bool_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (flag BOOL)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "flag")
    (DataType
      (Whitespace " ")
      (KeywordBool "BOOL")))
  (RParen ")"))"#
  );
}

/// CHARACTER alias - distinct kind from CHAR
#[test]
fn base__create_table__character_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (code CHARACTER(10))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "code")
    (DataType
      (Whitespace " ")
      (KeywordCharacter "CHARACTER")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}
