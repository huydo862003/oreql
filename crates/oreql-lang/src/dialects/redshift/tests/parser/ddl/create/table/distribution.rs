use super::*;

/// Redshift DISTSTYLE EVEN distributes rows evenly across slices
#[test]
fn redshift__create_table__diststyle_even__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT) DISTSTYLE EVEN",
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
  (RParen ")")
  (DiststyleProperty
    (Whitespace " ")
    (KeywordDiststyle "DISTSTYLE")
    (Whitespace " ")
    (Identifier "EVEN")))"#
  );
}

/// Redshift DISTKEY(col) distributes by a column value
#[test]
fn redshift__create_table__distkey__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT) DISTKEY(id)",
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
  (RParen ")")
  (DistKeyProperty
    (Whitespace " ")
    (KeywordDistkey "DISTKEY")
    (LParen "(")
    (Identifier "id")
    (RParen ")")))"#
  );
}

/// Redshift COMPOUND SORTKEY defines sort order for multiple columns
#[test]
fn redshift__create_table__compound_sortkey__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (a INT, b INT) COMPOUND SORTKEY(a, b)",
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

/// Redshift CREATE TABLE BACKUP, ENCODE AUTO, additional sort/dist options
#[test]
fn redshift__create_table__backup_encode_sortkey_variants__should_parse() {
  // BACKUP YES
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT) BACKUP YES",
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
  (RParen ")")
  (BackupProperty
    (Whitespace " ")
    (KeywordBackup "BACKUP")
    (Whitespace " ")
    (Identifier "YES")))"#
  );
  // INTERLEAVED SORTKEY
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT) INTERLEAVED SORTKEY (id)",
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
  (RParen ")")
  (SortKeyProperty
    (Whitespace " ")
    (KeywordInterleaved "INTERLEAVED")
    (Whitespace " ")
    (KeywordSortkey "SORTKEY")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")")))"#
  );
}

/// Redshift CREATE TABLE SORTKEY AUTO
#[test]
fn redshift__create_table__sortkey_auto__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT) SORTKEY AUTO",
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
  (RParen ")")
  (SortKeyProperty
    (Whitespace " ")
    (KeywordSortkey "SORTKEY")
    (Whitespace " ")
    (KeywordAuto "AUTO")))"#
  );
}
