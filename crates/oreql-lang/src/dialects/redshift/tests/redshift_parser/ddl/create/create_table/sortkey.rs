use super::*;

#[test]
fn redshift__create_table__sortkey__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT, created_at TIMESTAMP) SORTKEY(created_at)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "created_at")
    (DataType
      (Whitespace " ")
      (KeywordTimestamp "TIMESTAMP")))
  (RParen ")")
  (SortKeyProperty
    (Whitespace " ")
    (KeywordSortkey "SORTKEY")
    (LParen "(")
    (Identifier "created_at")
    (RParen ")")))"#
  );
}

#[test]
fn redshift__create_table__compound_sortkey__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT, a INT, b INT) COMPOUND SORTKEY(a, b)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (SortKeyProperty
    (Whitespace " ")
    (KeywordCompound "COMPOUND")
    (Whitespace " ")
    (KeywordSortkey "SORTKEY")
    (LParen "(")
    (Identifier "a")
    (Comma ",")
    (Whitespace " ")
    (Identifier "b")
    (RParen ")")))"#
  );
}

#[test]
fn redshift__create_table__interleaved_sortkey__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT, a INT, b INT) INTERLEAVED SORTKEY(a, b)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (SortKeyProperty
    (Whitespace " ")
    (KeywordInterleaved "INTERLEAVED")
    (Whitespace " ")
    (KeywordSortkey "SORTKEY")
    (LParen "(")
    (Identifier "a")
    (Comma ",")
    (Whitespace " ")
    (Identifier "b")
    (RParen ")")))"#
  );
}

#[test]
fn redshift__create_table__column_sortkey__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT, created_at TIMESTAMP SORTKEY)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "created_at")
    (DataType
      (Whitespace " ")
      (KeywordTimestamp "TIMESTAMP"))
    (SortKeyConstraint
      (Whitespace " ")
      (KeywordSortkey "SORTKEY")))
  (RParen ")"))"#
  );
}
