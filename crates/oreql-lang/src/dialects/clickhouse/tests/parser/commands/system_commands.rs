use super::*;

/// ClickHouse `OPTIMIZE TABLE t FINAL`: merges all parts into one
#[test]
fn clickhouse__optimize_table__final__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "OPTIMIZE TABLE t FINAL",
    r#"(OptimizeStatement
  (KeywordOptimize "OPTIMIZE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordFinal "FINAL"))"#
  );
}

/// ClickHouse `OPTIMIZE TABLE t PARTITION '2024-01' DEDUPLICATE`
#[test]
fn clickhouse__optimize_table__partition_deduplicate__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "OPTIMIZE TABLE t PARTITION '2024-01' DEDUPLICATE",
    r#"(OptimizeStatement
  (KeywordOptimize "OPTIMIZE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordPartition "PARTITION")
  (StringLiteral
    (Whitespace " ")
    (String "'2024-01'"))
  (Whitespace " ")
  (Identifier "DEDUPLICATE"))"#
  );
}

/// ClickHouse `SYSTEM STOP MERGES t`: pause background merges
#[test]
fn clickhouse__system__stop_merges__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SYSTEM STOP MERGES t",
    r#"(SystemStatement
  (KeywordSystem "SYSTEM")
  (Whitespace " ")
  (Identifier "STOP")
  (Whitespace " ")
  (Identifier "MERGES")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// ClickHouse `SYSTEM START MERGES`: resume background merges
#[test]
fn clickhouse__system__start_merges__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SYSTEM START MERGES",
    r#"(SystemStatement
  (KeywordSystem "SYSTEM")
  (Whitespace " ")
  (KeywordStart "START")
  (Whitespace " ")
  (Identifier "MERGES"))"#
  );
}

/// ClickHouse `SYSTEM FLUSH LOGS`: force-flush in-memory logs to tables
#[test]
fn clickhouse__system__flush_logs__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SYSTEM FLUSH LOGS",
    r#"(SystemStatement
  (KeywordSystem "SYSTEM")
  (Whitespace " ")
  (Identifier "FLUSH")
  (Whitespace " ")
  (Identifier "LOGS"))"#
  );
}

/// ClickHouse `KILL QUERY WHERE query_id = 'abc'`: terminate running queries
#[test]
fn clickhouse__kill_query__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "KILL QUERY WHERE query_id = 'abc'",
    r#"(KillStatement
  (KeywordKill "KILL")
  (Whitespace " ")
  (KeywordQuery "QUERY")
  (Whitespace " ")
  (KeywordWhere "WHERE")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "query_id")
    (Operator
      (Whitespace " ")
      (Eq "="))
    (StringLiteral
      (Whitespace " ")
      (String "'abc'"))))"#
  );
}

/// ClickHouse `KILL MUTATION WHERE table = 't' AND mutation_id = 'mutation_1'`
#[test]
fn clickhouse__kill_mutation__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "KILL MUTATION WHERE table = 't' AND mutation_id = 'mutation_1'",
    r#"(KillStatement
  (KeywordKill "KILL")
  (Whitespace " ")
  (Identifier "MUTATION")
  (Whitespace " ")
  (KeywordWhere "WHERE")
  (BinaryExpression
    (BinaryExpression
      (Whitespace " ")
      (KeywordTable "table")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'t'")))
    (Operator
      (Whitespace " ")
      (KeywordAnd "AND"))
    (BinaryExpression
      (Whitespace " ")
      (Identifier "mutation_id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'mutation_1'")))))"#
  );
}

/// ClickHouse `RENAME TABLE old TO new`: atomic table rename
#[test]
fn clickhouse__rename_table__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "RENAME TABLE old TO new",
    r#"(RenameTableStatement
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "old")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "new"))"#
  );
}

/// ClickHouse `EXCHANGE TABLES t1 AND t2`: atomic table swap
#[test]
fn clickhouse__exchange_tables__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "EXCHANGE TABLES t1 AND t2",
    r#"(ExchangeTablesStatement
  (KeywordExchange "EXCHANGE")
  (Whitespace " ")
  (Identifier "TABLES")
  (Whitespace " ")
  (Identifier "t1")
  (Whitespace " ")
  (KeywordAnd "AND")
  (Whitespace " ")
  (Identifier "t2"))"#
  );
}

/// ClickHouse `CHECK TABLE t`: verify table data integrity
#[test]
fn clickhouse__check_table__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CHECK TABLE t",
    r#"(CheckTableStatement
  (KeywordCheck "CHECK")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// ClickHouse `TRUNCATE TABLE t`: remove all rows from table
#[test]
fn clickhouse__truncate_table__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "TRUNCATE TABLE t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// ClickHouse `CREATE USER alice IDENTIFIED WITH plaintext_password BY 'pass'`
#[test]
fn clickhouse__create_user__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE USER alice IDENTIFIED WITH plaintext_password BY 'pass'",
    r#"(CreateUserStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (KeywordIdentified "IDENTIFIED")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (Identifier "plaintext_password")
  (Whitespace " ")
  (KeywordBy "BY")
  (StringLiteral
    (Whitespace " ")
    (String "'pass'")))"#
  );
}

/// ClickHouse `CREATE ROLE admin`: define a named role
#[test]
fn clickhouse__create_role__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE ROLE admin",
    r#"(CreateRoleStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "admin"))"#
  );
}

/// ClickHouse `DROP USER IF EXISTS alice`
#[test]
fn clickhouse__drop_user__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "DROP USER IF EXISTS alice",
    r#"(DropUserStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordUser "USER")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "alice"))"#
  );
}

/// ClickHouse `DETACH TABLE t`: detach a table without dropping data
#[test]
fn clickhouse__detach_table__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "DETACH TABLE t",
    r#"(DetachStatement
  (KeywordDetach "DETACH")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// ClickHouse `ATTACH TABLE t`: re-attach a previously detached table
#[test]
fn clickhouse__attach_table__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ATTACH TABLE t",
    r#"(AttachStatement
  (KeywordAttach "ATTACH")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// ClickHouse `SYSTEM FLUSH LOGS` - produces SystemStatement with FLUSH and LOGS as identifiers in body
#[test]
fn clickhouse__commands__system_flush_logs__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SYSTEM FLUSH LOGS",
    r#"(SystemStatement
  (KeywordSystem "SYSTEM")
  (Whitespace " ")
  (Identifier "FLUSH")
  (Whitespace " ")
  (Identifier "LOGS"))"#
  );
}
