use super::*;

#[test]
fn redshift__show__function__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SHOW FUNCTION f",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f"))"#
  );
}

#[test]
fn redshift__show__procedure__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SHOW PROCEDURE my_proc",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "my_proc"))"#
  );
}

#[test]
fn redshift__show__model__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SHOW MODEL m",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordModel "MODEL")
  (Whitespace " ")
  (Identifier "m"))"#
  );
}

#[test]
fn redshift__show__external_table__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SHOW EXTERNAL TABLE s.t",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "s")
  (Dot ".")
  (Identifier "t"))"#
  );
}

#[test]
fn redshift__show__tables__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SHOW TABLES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordTables "TABLES"))"#
  );
}

#[test]
fn redshift__show__columns__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SHOW COLUMNS FROM t",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordColumns "COLUMNS")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "t")))"#
  );
}

#[test]
fn redshift__show__all__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SHOW ALL",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordAll "ALL"))"#
  );
}

#[test]
fn redshift__show__databases__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SHOW DATABASES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "DATABASES"))"#
  );
}

#[test]
fn redshift__show__schemas__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SHOW SCHEMAS",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "SCHEMAS"))"#
  );
}

#[test]
fn redshift__show__views__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SHOW VIEWS",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordViews "VIEWS"))"#
  );
}

#[test]
fn redshift__show__search_path__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SHOW search_path",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "search_path"))"#
  );
}

#[test]
fn redshift__show__tables_in_schema__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SHOW TABLES IN SCHEMA myschema",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordTables "TABLES")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}

#[test]
fn redshift__show__columns_from__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SHOW COLUMNS FROM t IN SCHEMA myschema",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordColumns "COLUMNS")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}

#[test]
fn redshift__show__users__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SHOW USERS",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "USERS"))"#
  );
}

#[test]
fn redshift__show__groups__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SHOW GROUPS",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordGroups "GROUPS"))"#
  );
}

#[test]
fn redshift__show__roles__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SHOW ROLES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "ROLES"))"#
  );
}

#[test]
fn redshift__show__datashares__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SHOW DATASHARES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "DATASHARES"))"#
  );
}

#[test]
fn redshift__show__datashares_inbound__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SHOW DATASHARES INBOUND",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "DATASHARES")
  (Whitespace " ")
  (Identifier "INBOUND"))"#
  );
}

#[test]
fn redshift__show__datashares_outbound__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SHOW DATASHARES OUTBOUND",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "DATASHARES")
  (Whitespace " ")
  (Identifier "OUTBOUND"))"#
  );
}

#[test]
fn redshift__show__grants__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SHOW GRANTS TO ROLE analyst",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "GRANTS")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "analyst"))"#
  );
}
