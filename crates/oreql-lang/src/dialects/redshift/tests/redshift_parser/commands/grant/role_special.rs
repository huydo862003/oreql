use super::*;

#[test]
fn redshift__grant__role__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT ROLE admin TO user1",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (Identifier "admin")))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "user1"))))"#
  );
}

#[test]
fn redshift__grant__role__to_role__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT ROLE engineer TO ROLE manager",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (Identifier "engineer")))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (KeywordRole "ROLE")
      (Whitespace " ")
      (Identifier "manager"))))"#
  );
}

#[test]
fn redshift__grant__on_all_tables_in_schema__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT SELECT ON ALL TABLES IN SCHEMA myschema TO user1",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordSelect "SELECT")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordAll "ALL")
    (Whitespace " ")
    (KeywordTables "TABLES")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "myschema"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "user1"))))"#
  );
}

#[test]
fn redshift__grant__assumerole__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT ASSUMEROLE ON 'arn:aws:iam::123:role/myrole' TO alice FOR ALL",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (Identifier "ASSUMEROLE")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (String "'arn:aws:iam::123:role/myrole'"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "alice")))
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordAll "ALL"))"#
  );
}

#[test]
fn redshift__grant__all_on_all_procedures_in_schema__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT ALL ON ALL PROCEDURES IN SCHEMA myschema TO user1",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordAll "ALL")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordAll "ALL")
    (Whitespace " ")
    (KeywordProcedures "PROCEDURES")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "myschema"))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "user1"))))"#
  );
}

#[test]
fn redshift__grant__select_on_external_table__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "GRANT SELECT ON TABLE ext_schema.orders TO user1",
    r#"(GrantStatement
  (KeywordGrant "GRANT")
  (PrivilegeList
    (Privilege
      (Whitespace " ")
      (KeywordSelect "SELECT")))
  (GrantTargetClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (DotExpression
      (Whitespace " ")
      (Identifier "ext_schema")
      (Dot ".")
      (Identifier "orders")))
  (Whitespace " ")
  (KeywordTo "TO")
  (GranteeList
    (Grantee
      (Whitespace " ")
      (Identifier "user1"))))"#
  );
}
