use super::*;

#[test]
fn mysql__flush__tables__should_parse() {
  assert_tree!(
    MysqlDialect,
    "FLUSH TABLES",
    r#"(FlushStatement
  (KeywordFlush "FLUSH")
  (Whitespace " ")
  (KeywordTables "TABLES"))"#
  );
}

#[test]
fn mysql__flush__privileges__should_parse() {
  assert_tree!(
    MysqlDialect,
    "FLUSH PRIVILEGES",
    r#"(FlushStatement
  (KeywordFlush "FLUSH")
  (Whitespace " ")
  (Identifier "PRIVILEGES"))"#
  );
}

#[test]
fn mysql__optimize__table__should_parse() {
  assert_tree!(
    MysqlDialect,
    "OPTIMIZE TABLE t",
    r#"(OptimizeTableStatement
  (KeywordOptimize "OPTIMIZE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn mysql__repair__table__should_parse() {
  assert_tree!(
    MysqlDialect,
    "REPAIR TABLE t",
    r#"(RepairTableStatement
  (KeywordRepair "REPAIR")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// MySQL `ANALYZE TABLE t`: analyze table statistics (TABLE keyword form)
#[test]
fn mysql__analyze_table__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ANALYZE TABLE t",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// MySQL `SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'error'`: raise a user-defined error
#[test]
fn mysql__signal_sqlstate__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'error'",
    r#"(SignalStatement
  (KeywordSignal "SIGNAL")
  (Whitespace " ")
  (Identifier "SQLSTATE")
  (Whitespace " ")
  (String "'45000'")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "MESSAGE_TEXT")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'error'")))"#
  );
}

/// MySQL `RESIGNAL`: re-raise the current condition in a handler
#[test]
fn mysql__resignal__should_parse() {
  assert_tree!(
    MysqlDialect,
    "RESIGNAL",
    r#"(ResignalStatement
  (KeywordResignal "RESIGNAL"))"#
  );
}

/// MySQL `DO SLEEP(1)`: execute an expression without returning a result set
#[test]
fn mysql__do_expr__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DO SLEEP(1)",
    r#"(DoStatement
  (KeywordDo "DO")
  (CallExpression
    (Whitespace " ")
    (Identifier "SLEEP")
    (LParen "(")
    (NumberLiteral
      (Number "1"))
    (RParen ")")))"#
  );
}

/// MySQL `SET SESSION sql_mode = 'STRICT_TRANS_TABLES'`: set session variable
#[test]
fn mysql__set_session__variable__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SET SESSION sql_mode = 'STRICT_TRANS_TABLES'",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordSession "SESSION")
  (Whitespace " ")
  (Identifier "sql_mode")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'STRICT_TRANS_TABLES'")))"#
  );
}

/// MySQL `SET GLOBAL max_connections = 100`: set global variable
#[test]
fn mysql__set_global__variable__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SET GLOBAL max_connections = 100",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordGlobal "GLOBAL")
  (Whitespace " ")
  (Identifier "max_connections")
  (Whitespace " ")
  (Eq "=")
  (NumberLiteral
    (Whitespace " ")
    (Number "100")))"#
  );
}

/// MySQL `SIGNAL condition_name`: raise a user-defined condition
#[test]
fn mysql__commands__signal__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SIGNAL my_error",
    r#"(SignalStatement
  (KeywordSignal "SIGNAL")
  (Whitespace " ")
  (Identifier "my_error"))"#
  );
}
