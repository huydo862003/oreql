use super::*;

#[test]
fn redshift__alter_datashare__add_table__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER DATASHARE myshare ADD TABLE t",
    r#"(AlterDatashareStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDatashare "DATASHARE")
  (Whitespace " ")
  (Identifier "myshare")
  (AlterDatashareAddClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (Whitespace " ")
    (Identifier "t")))"#
  );
}

#[test]
fn redshift__alter_datashare__add_schema__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER DATASHARE myshare ADD SCHEMA public",
    r#"(AlterDatashareStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDatashare "DATASHARE")
  (Whitespace " ")
  (Identifier "myshare")
  (AlterDatashareAddClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (KeywordPublic "public")))"#
  );
}

#[test]
fn redshift__alter_datashare__remove_table__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER DATASHARE salesshare REMOVE TABLE public.orders",
    r#"(AlterDatashareStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDatashare "DATASHARE")
  (Whitespace " ")
  (Identifier "salesshare")
  (AlterDatashareRemoveClause
    (Whitespace " ")
    (Identifier "REMOVE")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (Whitespace " ")
    (KeywordPublic "public")
    (Dot ".")
    (Identifier "orders")))"#
  );
}

#[test]
fn redshift__alter_datashare__remove_schema__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER DATASHARE salesshare REMOVE SCHEMA public",
    r#"(AlterDatashareStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDatashare "DATASHARE")
  (Whitespace " ")
  (Identifier "salesshare")
  (AlterDatashareRemoveClause
    (Whitespace " ")
    (Identifier "REMOVE")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (KeywordPublic "public")))"#
  );
}

#[test]
fn redshift__alter_datashare__set_publicaccessible__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER DATASHARE salesshare SET PUBLICACCESSIBLE TRUE",
    r#"(AlterDatashareStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDatashare "DATASHARE")
  (Whitespace " ")
  (Identifier "salesshare")
  (AlterDatashareSetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (Identifier "PUBLICACCESSIBLE")
    (Whitespace " ")
    (KeywordTrue "TRUE")))"#
  );
}
