use super::*;

#[test]
fn postgres__alter_table__disable_row_level_security__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE orders DISABLE ROW LEVEL SECURITY",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "orders")
  (RowLevelSecurityClause
    (Whitespace " ")
    (KeywordDisable "DISABLE")
    (Whitespace " ")
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordLevel "LEVEL")
    (Whitespace " ")
    (KeywordSecurity "SECURITY")))"#
  );
}

#[test]
fn postgres__alter_table__force_row_level_security__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE orders FORCE ROW LEVEL SECURITY",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "orders")
  (RowLevelSecurityClause
    (Whitespace " ")
    (KeywordForce "FORCE")
    (Whitespace " ")
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordLevel "LEVEL")
    (Whitespace " ")
    (KeywordSecurity "SECURITY")))"#
  );
}

#[test]
fn postgres__alter_table__no_force_row_level_security__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE orders NO FORCE ROW LEVEL SECURITY",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "orders")
  (RowLevelSecurityClause
    (Whitespace " ")
    (KeywordNo "NO")
    (Whitespace " ")
    (KeywordForce "FORCE")
    (Whitespace " ")
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordLevel "LEVEL")
    (Whitespace " ")
    (KeywordSecurity "SECURITY")))"#
  );
}

#[test]
fn postgres__alter_table__enable_row_level_security__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE orders ENABLE ROW LEVEL SECURITY",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "orders")
  (RowLevelSecurityClause
    (Whitespace " ")
    (KeywordEnable "ENABLE")
    (Whitespace " ")
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordLevel "LEVEL")
    (Whitespace " ")
    (KeywordSecurity "SECURITY")))"#
  );
}
