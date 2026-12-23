use super::*;

#[test]
fn hive__show__functions__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW FUNCTIONS",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "FUNCTIONS"))"#
  );
}

#[test]
fn hive__show__views__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW VIEWS",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "VIEWS"))"#
  );
}

#[test]
fn hive__show__indexes__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW INDEXES ON t",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "INDEXES")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn hive__show__tblproperties__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW TBLPROPERTIES t",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordTblproperties "TBLPROPERTIES")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn hive__show__tables_like__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW TABLES LIKE 'sales_*'",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordTables "TABLES")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'sales_*'")))"#
  );
}

#[test]
fn hive__show__schemas__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW SCHEMAS",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordSchemas "SCHEMAS"))"#
  );
}

#[test]
fn hive__show__create_table__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW CREATE TABLE t",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn hive__show__columns__from__should_parse() {
  assert_tree!(
    HiveDialect,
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
fn hive__show__tables__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW TABLES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordTables "TABLES"))"#
  );
}

#[test]
fn hive__show__databases__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW DATABASES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordDatabases "DATABASES"))"#
  );
}

#[test]
fn hive__show__partitions__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW PARTITIONS t",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordPartitions "PARTITIONS")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn hive__show__locks__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW LOCKS",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "LOCKS"))"#
  );
}

#[test]
fn hive__show__compactions__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW COMPACTIONS",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "COMPACTIONS"))"#
  );
}

#[test]
fn hive__show__transactions__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW TRANSACTIONS",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "TRANSACTIONS"))"#
  );
}

#[test]
fn hive__show__conf__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW CONF hive.exec.mode.local.auto",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "CONF")
  (Whitespace " ")
  (Identifier "hive")
  (Dot ".")
  (Identifier "exec")
  (Dot ".")
  (KeywordMode "mode")
  (Dot ".")
  (KeywordLocal "local")
  (Dot ".")
  (Identifier "auto"))"#
  );
}

#[test]
fn hive__show__partitions_where__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW PARTITIONS t WHERE dt > '2024-01-01'",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordPartitions "PARTITIONS")
  (Whitespace " ")
  (Identifier "t")
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "dt")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (StringLiteral
        (Whitespace " ")
        (String "'2024-01-01'")))))"#
  );
}

#[test]
fn hive__show__partitions_with_spec__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW PARTITIONS t PARTITION (dt='2024-01-01')",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordPartitions "PARTITIONS")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordPartition "PARTITION")
  (Whitespace " ")
  (LParen "(")
  (Identifier "dt")
  (Eq "=")
  (String "'2024-01-01'")
  (RParen ")"))"#
  );
}

#[test]
fn hive__show__table_extended__should_parse() {
  assert_tree!(
    HiveDialect,
    "SHOW TABLE EXTENDED LIKE 'sales_*'",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (KeywordExtended "EXTENDED")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'sales_*'")))"#
  );
}
