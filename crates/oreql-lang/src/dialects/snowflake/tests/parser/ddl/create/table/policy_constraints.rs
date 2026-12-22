use super::*;

/// Snowflake column IDENTITY (start, step) extended form
#[test]
fn snowflake__create_table__column_identity_start_step_policy__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT IDENTITY(1, 1))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (GeneratedIdentityConstraint
      (Whitespace " ")
      (KeywordIdentity "IDENTITY")
      (TupleExpression
        (LParen "(")
        (NumberLiteral
          (Number "1"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// Snowflake column IDENTITY START n INCREMENT n ORDER
#[test]
fn snowflake__create_table__column_identity_start_increment_policy__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT IDENTITY START 1 INCREMENT 1 ORDER)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (GeneratedIdentityConstraint
      (Whitespace " ")
      (KeywordIdentity "IDENTITY")
      (Whitespace " ")
      (KeywordStart "START")
      (Whitespace " ")
      (Number "1")
      (Whitespace " ")
      (KeywordIncrement "INCREMENT")
      (Whitespace " ")
      (Number "1")
      (Whitespace " ")
      (Identifier "ORDER")))
  (RParen ")"))"#
  );
}

/// Snowflake column IDENTITY START n INCREMENT n NOORDER
#[test]
fn snowflake__create_table__column_identity_start_increment_noorder__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT IDENTITY START 1 INCREMENT 1 NOORDER)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (GeneratedIdentityConstraint
      (Whitespace " ")
      (KeywordIdentity "IDENTITY")
      (Whitespace " ")
      (KeywordStart "START")
      (Whitespace " ")
      (Number "1")
      (Whitespace " ")
      (KeywordIncrement "INCREMENT")
      (Whitespace " ")
      (Number "1")
      (Whitespace " ")
      (Identifier "NOORDER")))
  (RParen ")"))"#
  );
}

/// Snowflake column AGGREGATION POLICY name ENTITY KEY (col)
#[test]
fn snowflake__create_table__column_aggregation_policy_entity_key__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT AGGREGATION POLICY ap ENTITY KEY (id))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (AggregationPolicyConstraint
      (Whitespace " ")
      (Identifier "AGGREGATION")
      (Whitespace " ")
      (KeywordPolicy "POLICY")
      (Whitespace " ")
      (Identifier "ap")
      (Whitespace " ")
      (Identifier "ENTITY")
      (Whitespace " ")
      (KeywordKey "KEY")
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")")))
  (RParen ")"))"#
  );
}

/// Snowflake column AGGREGATION POLICY name (no entity key)
#[test]
fn snowflake__create_table__column_aggregation_policy__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT AGGREGATION POLICY ap)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (AggregationPolicyConstraint
      (Whitespace " ")
      (Identifier "AGGREGATION")
      (Whitespace " ")
      (KeywordPolicy "POLICY")
      (Whitespace " ")
      (Identifier "ap")))
  (RParen ")"))"#
  );
}

/// Snowflake column JOIN POLICY name ALLOWED JOIN KEYS (col)
#[test]
fn snowflake__create_table__column_join_policy_allowed_join_keys__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT JOIN POLICY jp ALLOWED JOIN KEYS (id))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (JoinPolicyConstraint
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (Whitespace " ")
      (KeywordPolicy "POLICY")
      (Whitespace " ")
      (Identifier "jp")
      (Whitespace " ")
      (Identifier "ALLOWED")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (Whitespace " ")
      (Identifier "KEYS")
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")")))
  (RParen ")"))"#
  );
}

/// Snowflake column JOIN POLICY name (no allowed join keys)
#[test]
fn snowflake__create_table__column_join_policy__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT JOIN POLICY jp)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (JoinPolicyConstraint
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (Whitespace " ")
      (KeywordPolicy "POLICY")
      (Whitespace " ")
      (Identifier "jp")))
  (RParen ")"))"#
  );
}

/// Snowflake CREATE TABLE t ... WITH CONTACT (purpose = contact_name)
#[test]
fn snowflake__create_table__with_contact__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT) WITH CONTACT (purpose = contact_name)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (WithContactProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (Identifier "CONTACT")
    (Whitespace " ")
    (LParen "(")
    (Identifier "purpose")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Identifier "contact_name")
    (RParen ")")))"#
  );
}

/// Snowflake CREATE TABLE t ... STORAGE LIFECYCLE POLICY name ON (col)
#[test]
fn snowflake__create_table__storage_lifecycle_policy__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT) STORAGE LIFECYCLE POLICY p ON (id)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (StorageLifecyclePolicyProperty
    (Whitespace " ")
    (Identifier "STORAGE")
    (Whitespace " ")
    (Identifier "LIFECYCLE")
    (Whitespace " ")
    (KeywordPolicy "POLICY")
    (Whitespace " ")
    (Identifier "p")
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")")))"#
  );
}
