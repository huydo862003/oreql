use super::*;

/// Redshift ALTER TABLE ALTER SORTKEY (col)
#[test]
fn redshift__alter_table__alter_sortkey__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ALTER SORTKEY (id)",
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
    (Identifier "id")
    (RParen ")")))"#
  );
}

/// Redshift ALTER TABLE ALTER SORTKEY AUTO
#[test]
fn redshift__alter_table__alter_sortkey_auto__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ALTER SORTKEY AUTO",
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
    (KeywordAuto "AUTO")))"#
  );
}

/// Redshift ALTER TABLE ALTER SORTKEY NONE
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
