use super::*;

/// Oracle COMMENT ON TABLE
#[test]
fn oracle__comment_on_table__should_parse() {
  assert_tree!(
    OracleDialect,
    "COMMENT ON TABLE t IS 'description'",
    r#"(CommentTableStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'description'")))"#
  );
}

/// Oracle COMMENT ON COLUMN
#[test]
fn oracle__comment_on_column__should_parse() {
  assert_tree!(
    OracleDialect,
    "COMMENT ON COLUMN t.col IS 'description'",
    r#"(CommentColumnStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (DotExpression
    (Whitespace " ")
    (Identifier "t")
    (Dot ".")
    (Identifier "col"))
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'description'")))"#
  );
}

/// Oracle `SHUTDOWN IMMEDIATE`: database admin command
#[test]
fn oracle__shutdown_immediate__should_parse() {
  assert_tree!(
    OracleDialect,
    "SHUTDOWN IMMEDIATE",
    r#"(ShutdownStatement
  (KeywordShutdown "SHUTDOWN")
  (Whitespace " ")
  (KeywordImmediate "IMMEDIATE"))"#
  );
}

/// Oracle `STARTUP MOUNT`: database admin command
#[test]
fn oracle__startup_mount__should_parse() {
  assert_tree!(
    OracleDialect,
    "STARTUP MOUNT",
    r#"(StartupStatement
  (KeywordStartup "STARTUP")
  (Whitespace " ")
  (Identifier "MOUNT"))"#
  );
}

/// Oracle `SHOW ERRORS`: parses correctly as ShowStatement
#[test]
fn oracle__show_errors__should_parse() {
  assert_tree!(
    OracleDialect,
    "SHOW ERRORS",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "ERRORS"))"#
  );
}

/// Oracle `SHOW PARAMETER max_connections`: parses correctly as ShowStatement
#[test]
fn oracle__show_parameter__should_parse() {
  assert_tree!(
    OracleDialect,
    "SHOW PARAMETER max_connections",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "PARAMETER")
  (Whitespace " ")
  (Identifier "max_connections"))"#
  );
}

/// Oracle `ALTER SESSION SET NLS_DATE_FORMAT = 'YYYY-MM-DD'`
/// Parses correctly as AlterSessionStatement
#[test]
fn oracle__alter_session_set__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER SESSION SET NLS_DATE_FORMAT = 'YYYY-MM-DD'",
    r#"(AlterSessionStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSession "SESSION")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "NLS_DATE_FORMAT")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'YYYY-MM-DD'")))"#
  );
}

/// Oracle `USE my_database`: Oracle doesn't use USE, but it parses via base dialect as UseStatement
#[test]
fn oracle__commands__use__parses_as_use_statement() {
  assert_tree!(
    OracleDialect,
    "USE my_database",
    r#"(UseStatement
  (KeywordUse "USE")
  (Whitespace " ")
  (Identifier "my_database"))"#,
    vec![]
  );
}
