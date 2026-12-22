use super::*;

/// MySQL `LOCK TABLES t READ`: acquire read lock on table
#[test]
fn mysql__lock_tables__read__should_parse() {
  assert_tree!(
    MysqlDialect,
    "LOCK TABLES t READ",
    r#"(LockTablesStatement
  (KeywordLock "LOCK")
  (Whitespace " ")
  (KeywordTables "TABLES")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordRead "READ"))"#
  );
}

/// MySQL `UNLOCK TABLES`: release all table locks
#[test]
fn mysql__unlock_tables__should_parse() {
  assert_tree!(
    MysqlDialect,
    "UNLOCK TABLES",
    r#"(UnlockTablesStatement
  (KeywordUnlock "UNLOCK")
  (Whitespace " ")
  (KeywordTables "TABLES"))"#
  );
}

/// MySQL `SET @var := 1`: set user-defined variable
#[test]
fn mysql__set_user_variable__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SET @var := 1",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (At "@")
  (Identifier "var")
  (Whitespace " ")
  (ColonEq ":=")
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}

/// MySQL `SET @@global.max_connections = 100`: set global system variable via `@@` prefix
#[test]
fn mysql__set_global_double_at__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SET @@global.max_connections = 100",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (DAt "@@")
  (KeywordGlobal "global")
  (Dot ".")
  (Identifier "max_connections")
  (Whitespace " ")
  (Eq "=")
  (NumberLiteral
    (Whitespace " ")
    (Number "100")))"#
  );
}
