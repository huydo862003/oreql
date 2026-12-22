use super::*;

/// Redshift ALTER TABLE ALTER DISTSTYLE EVEN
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

/// Redshift ALTER TABLE ALTER DISTSTYLE KEY DISTKEY col
#[test]
fn redshift__alter_table__alter_diststyle_key__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ALTER DISTSTYLE KEY DISTKEY id",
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
    (KeywordKey "KEY")
    (Whitespace " ")
    (KeywordDistkey "DISTKEY")
    (Whitespace " ")
    (Identifier "id")))"#
  );
}

/// Redshift ALTER TABLE ALTER DISTSTYLE AUTO
#[test]
fn redshift__alter_table__alter_diststyle_auto__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ALTER DISTSTYLE AUTO",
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
    (KeywordAuto "AUTO")))"#
  );
}

/// Redshift ALTER TABLE ... ALTER DISTKEY col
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

/// Redshift ALTER TABLE ... ALTER DISTSTYLE ALL
#[test]
fn redshift__alter_table__alter_diststyle__should_parse() {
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

/// Redshift ALTER TABLE ... ALTER COMPOUND SORTKEY(cols)
#[test]
fn redshift__alter_table__alter_compound_sortkey__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ALTER COMPOUND SORTKEY(a, b)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordCompound "COMPOUND")
  (AlterTableSortKeyClause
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
