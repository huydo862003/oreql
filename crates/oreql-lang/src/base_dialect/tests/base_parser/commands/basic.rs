use super::*;

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::{OreqlDiagnosticKind, OreqlStringPool};

/* SET */

#[test]
fn set_session_variable() {
  assert_tree!(
    "SET search_path = public",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "search_path")
  (Whitespace " ")
  (Eq "=")
  (ColumnReference
    (Whitespace " ")
    (Identifier "public")))"#
  );
}

#[test]
fn set_statement() {
  assert_tree!(
    "SET search_path = public",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "search_path")
  (Whitespace " ")
  (Eq "=")
  (ColumnReference
    (Whitespace " ")
    (Identifier "public")))"#
  );
}

/* USE */

#[test]
fn use_database() {
  assert_tree!(
    "USE mydb",
    r#"(UseStatement
  (KeywordUse "USE")
  (DatabaseReference
    (Whitespace " ")
    (Identifier "mydb")))"#
  );
}

#[test]
fn use_statement() {
  assert_tree!(
    "USE mydb",
    r#"(UseStatement
  (KeywordUse "USE")
  (DatabaseReference
    (Whitespace " ")
    (Identifier "mydb")))"#
  );
}

/* DESCRIBE */

#[test]
fn describe_table() {
  assert_tree!(
    "DESCRIBE t",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}

#[test]
fn describe_statement() {
  assert_tree!(
    "DESCRIBE users",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (TableReference
    (Whitespace " ")
    (Identifier "users")))"#
  );
}

/* CALL */

#[test]
fn call_procedure() {
  assert_tree!(
    "CALL my_proc(1, 2)",
    r#"(CallStatement
  (KeywordCall "CALL")
  (FunctionReference
    (Whitespace " ")
    (Identifier "my_proc"))
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

#[test]
fn call_statement() {
  assert_tree!(
    "CALL my_proc(1, 2)",
    r#"(CallStatement
  (KeywordCall "CALL")
  (FunctionReference
    (Whitespace " ")
    (Identifier "my_proc"))
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

/* COPY */

#[test]
fn copy_from() {
  assert_tree!(
    "COPY t FROM 'file.csv'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (String "'file.csv'"))"#
  );
}

#[test]
fn copy_statement() {
  assert_tree!(
    "COPY users FROM '/tmp/data.csv'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (String "'/tmp/data.csv'"))"#
  );
}

/* SAVEPOINT / RELEASE */

#[test]
fn savepoint_statement() {
  assert_tree!(
    "SAVEPOINT sp1",
    r#"(SavepointStatement
  (KeywordSavepoint "SAVEPOINT")
  (Whitespace " ")
  (Identifier "sp1"))"#
  );
}

#[test]
fn release_savepoint_statement() {
  assert_tree!(
    "RELEASE SAVEPOINT sp1",
    r#"(ReleaseSavepointStatement
  (KeywordRelease "RELEASE")
  (Whitespace " ")
  (KeywordSavepoint "SAVEPOINT")
  (Whitespace " ")
  (Identifier "sp1"))"#
  );
}

/* LOCK / ANALYZE / VACUUM / REFRESH / PRAGMA */

#[test]
fn lock_statement() {
  assert_tree!(
    "LOCK TABLE users",
    r#"(LockStatement
  (KeywordLock "LOCK")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "users")))"#
  );
}

#[test]
fn analyze_statement() {
  assert_tree!(
    "ANALYZE users",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (TableReference
    (Whitespace " ")
    (Identifier "users")))"#
  );
}

#[test]
fn vacuum_statement() {
  assert_tree!(
    "VACUUM",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM"))"#
  );
}

#[test]
fn refresh_statement() {
  assert_tree!(
    "REFRESH MATERIALIZED VIEW mv1",
    r#"(RefreshStatement
  (KeywordRefresh "REFRESH")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (TableReference
    (Whitespace " ")
    (Identifier "mv1")))"#
  );
}

#[test]
fn pragma_statement() {
  assert_tree!(
    "PRAGMA journal_mode",
    r#"(PragmaStatement
  (KeywordPragma "PRAGMA")
  (ColumnReference
    (Whitespace " ")
    (Identifier "journal_mode")))"#
  );
}

/* SHOW */

#[test]
fn show_tables_from_like() {
  assert_tree!(
    "SHOW FULL TABLES FROM mydb LIKE 'user%'",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordFull "FULL")
  (Whitespace " ")
  (Identifier "TABLES")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "mydb")))
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'user%'")))"#
  );
}

#[test]
fn show_create_table() {
  assert_tree!(
    "SHOW CREATE TABLE users",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "users")))"#
  );

  assert_tree!(
    "SHOW TABLE STATUS FROM mydb",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "STATUS")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "mydb"))))"#
  );
}

/* EXECUTE / FETCH / DECLARE */

#[test]
fn execute_procedure_and_immediate() {
  assert_tree!(
    "EXECUTE my_proc(1, 'a')",
    r#"(ExecuteStatement
  (KeywordExecute "EXECUTE")
  (FunctionReference
    (Whitespace " ")
    (Identifier "my_proc"))
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'a'"))
  (RParen ")"))"#
  );

  assert_tree!(
    "EXECUTE IMMEDIATE 'SELECT 1'",
    r#"(ExecuteStatement
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (KeywordImmediate "IMMEDIATE")
  (StringLiteral
    (Whitespace " ")
    (String "'SELECT 1'")))"#
  );
}

#[test]
fn fetch_next_from_cursor() {
  assert_tree!(
    "FETCH NEXT FROM my_cursor",
    r#"(FetchStatement
  (KeywordFetch "FETCH")
  (Whitespace " ")
  (KeywordNext "NEXT")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "my_cursor"))"#
  );

  assert_tree!(
    "FETCH FORWARD 10 FROM my_cursor",
    r#"(FetchStatement
  (KeywordFetch "FETCH")
  (Whitespace " ")
  (Identifier "FORWARD")
  (Whitespace " ")
  (Number "10")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "my_cursor"))"#
  );
}

#[test]
fn declare_variable_and_cursor() {
  assert_tree!(
    "DECLARE x INT DEFAULT 10",
    r#"(DeclareStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "x")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (KeywordDefault "DEFAULT")
  (NumberLiteral
    (Whitespace " ")
    (Number "10")))"#
  );

  assert_tree!(
    "DECLARE cur CURSOR FOR SELECT 1",
    r#"(DeclareStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "cur")
  (Whitespace " ")
  (Identifier "CURSOR")
  (Whitespace " ")
  (KeywordFor "FOR")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/* COMMENT ON */

#[test]
fn comment_on_table_and_column() {
  assert_tree!(
    "COMMENT ON TABLE users IS 'User accounts'",
    r#"(CommentTableStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'User accounts'")))"#
  );

  assert_tree!(
    "COMMENT ON COLUMN users.email IS 'Primary email'",
    r#"(CommentColumnStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (ColumnReference
    (Whitespace " ")
    (Identifier "users")
    (Dot ".")
    (Identifier "email"))
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'Primary email'")))"#
  );
}

#[test]
fn comment_on_unknown_object_emits_diagnostic() {
  let pool = OreqlStringPool::new("COMMENT ON FOOBAR x IS 'test'");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert_eq!(
    ctx
      .diagnostics
      .iter()
      .map(|diag| &diag.kind)
      .collect::<Vec<_>>(),
    vec![&OreqlDiagnosticKind::ExpectedOneOf {
      expected: "TABLE, COLUMN, VIEW, INDEX, SCHEMA, DATABASE, or FUNCTION",
    }]
  );
}

#[test]
fn comment_on_schema_uses_schema_reference() {
  assert_tree!(
    "COMMENT ON SCHEMA analytics IS 'Reporting schema'",
    r#"(CommentSchemaStatement
  (KeywordComment "COMMENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (SchemaReference
    (Whitespace " ")
    (Identifier "analytics"))
  (Whitespace " ")
  (KeywordIs "IS")
  (StringLiteral
    (Whitespace " ")
    (String "'Reporting schema'")))"#
  );
}

/* Diagnostics */

#[test]
fn show_and_copy_missing_clauses_emit_diagnostics() {
  let pool = OreqlStringPool::new("SHOW");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert_eq!(
    ctx
      .diagnostics
      .iter()
      .map(|diag| &diag.kind)
      .collect::<Vec<_>>(),
    vec![&OreqlDiagnosticKind::ExpectedOneOf {
      expected: "SHOW subject",
    }]
  );

  let pool = OreqlStringPool::new("COPY t");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert_eq!(
    ctx
      .diagnostics
      .iter()
      .map(|diag| &diag.kind)
      .collect::<Vec<_>>(),
    vec![&OreqlDiagnosticKind::ExpectedOneOf {
      expected: "FROM or TO",
    }]
  );
}

/* Extended hooks */

#[test]
fn utility_statement_extended_hooks() {
  assert_tree!(
    "SET GLOBAL a = 1, b = 2",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordGlobal "GLOBAL")
  (Whitespace " ")
  (Identifier "a")
  (Whitespace " ")
  (Eq "=")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Whitespace " ")
  (Eq "=")
  (NumberLiteral
    (Whitespace " ")
    (Number "2")))"#
  );

  assert_tree!(
    "USE SCHEMA analytics",
    r#"(UseStatement
  (KeywordUse "USE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (DatabaseReference
    (Whitespace " ")
    (Identifier "analytics")))"#
  );

  assert_tree!(
    "DESCRIBE VIEW v1",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (TableReference
    (Whitespace " ")
    (Identifier "v1")))"#
  );

  assert_tree!(
    "REFRESH MATERIALIZED VIEW CONCURRENTLY mv WITH NO DATA",
    r#"(RefreshStatement
  (KeywordRefresh "REFRESH")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (KeywordConcurrently "CONCURRENTLY")
  (TableReference
    (Whitespace " ")
    (Identifier "mv"))
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordNo "NO")
  (Whitespace " ")
  (KeywordData "DATA"))"#
  );

  assert_tree!(
    "VACUUM main INTO 'backup.db'",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (TableReference
    (Whitespace " ")
    (Identifier "main"))
  (Whitespace " ")
  (KeywordInto "INTO")
  (StringLiteral
    (Whitespace " ")
    (String "'backup.db'")))"#
  );

  assert_tree!(
    "LOAD DATA LOCAL '/tmp/data.csv' INTO TABLE t",
    r#"(LoadStatement
  (KeywordLoad "LOAD")
  (Whitespace " ")
  (KeywordData "DATA")
  (Whitespace " ")
  (KeywordLocal "LOCAL")
  (StringLiteral
    (Whitespace " ")
    (String "'/tmp/data.csv'"))
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}
