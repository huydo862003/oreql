use super::*;

#[test]
fn redshift__alter_table__alter_column_encode__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ALTER COLUMN c ENCODE LZO",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "c")
    (AlterColumnEncodeClause
      (Whitespace " ")
      (KeywordEncode "ENCODE")
      (Whitespace " ")
      (Identifier "LZO"))))"#
  );
}

#[test]
fn redshift__alter_table__alter_distkey__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ALTER DISTKEY id",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAlter "ALTER")
  (AlterTableDistKeyClause
    (Whitespace " ")
    (KeywordDistkey "DISTKEY")
    (Whitespace " ")
    (Identifier "id")))"#
  );
}

#[test]
fn redshift__alter_table__alter_diststyle_all__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ALTER DISTSTYLE ALL",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAlter "ALTER")
  (AlterTableDistStyleClause
    (Whitespace " ")
    (KeywordDiststyle "DISTSTYLE")
    (Whitespace " ")
    (KeywordAll "ALL")))"#
  );
}

#[test]
fn redshift__alter_table__alter_diststyle_even__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ALTER DISTSTYLE EVEN",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAlter "ALTER")
  (AlterTableDistStyleClause
    (Whitespace " ")
    (KeywordDiststyle "DISTSTYLE")
    (Whitespace " ")
    (Identifier "EVEN")))"#
  );
}

#[test]
fn redshift__alter_table__alter_sortkey__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ALTER SORTKEY (created_at, id)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAlter "ALTER")
  (AlterTableSortKeyClause
    (Whitespace " ")
    (KeywordSortkey "SORTKEY")
    (Whitespace " ")
    (LParen "(")
    (Identifier "created_at")
    (Comma ",")
    (Whitespace " ")
    (Identifier "id")
    (RParen ")")))"#
  );
}

#[test]
fn redshift__alter_table__alter_sortkey_none__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ALTER SORTKEY NONE",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAlter "ALTER")
  (AlterTableSortKeyClause
    (Whitespace " ")
    (KeywordSortkey "SORTKEY")
    (Whitespace " ")
    (Identifier "NONE")))"#
  );
}
