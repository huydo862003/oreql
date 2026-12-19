use super::*;

#[test]
fn base__create_table__keyword_abort_as_table_name() {
  assert_tree!(
    "CREATE TABLE abort (id INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (KeywordAbort "abort"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}

#[test]
fn base__create_table__keyword_mode_as_column_name() {
  assert_tree!(
    "CREATE TABLE t (mode INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (KeywordMode "mode")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}

#[test]
fn base__create_table__keyword_exclusive_as_column_name() {
  assert_tree!(
    "CREATE TABLE t (exclusive INT, share TEXT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (KeywordExclusive "exclusive")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (KeywordShare "share")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (RParen ")"))"#
  );
}

#[test]
fn base__create_table__keyword_transaction_as_table_name() {
  assert_tree!(
    "CREATE TABLE transaction (work INT, cursor TEXT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (KeywordTransaction "transaction"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (KeywordWork "work")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (KeywordCursor "cursor")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (RParen ")"))"#
  );
}
