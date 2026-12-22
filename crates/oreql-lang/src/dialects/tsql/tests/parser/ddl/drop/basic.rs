use super::*;

/// T-SQL DROP VIEW
#[test]
fn tsql__drop_view__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DROP VIEW v",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v"))"#
  );
}

/// T-SQL DROP VIEW IF EXISTS
#[test]
fn tsql__drop_view__if_exists__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DROP VIEW IF EXISTS v",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "v"))"#
  );
}

/// T-SQL DROP INDEX with ON table
#[test]
fn tsql__drop_index__on_table__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DROP INDEX idx ON t",
    r#"(DropIndexStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// T-SQL DROP INDEX IF EXISTS
#[test]
fn tsql__drop_index__if_exists__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DROP INDEX IF EXISTS idx ON t",
    r#"(DropIndexStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
