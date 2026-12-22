use super::*;

/// Snowflake computed column GENERATED ALWAYS AS (expr) VIRTUAL
#[test]
fn snowflake__create_table__generated_always_as__virtual__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT, total FLOAT GENERATED ALWAYS AS (price * qty) VIRTUAL)",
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
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "total")
    (DataType
      (Whitespace " ")
      (KeywordFloat "FLOAT"))
    (GeneratedExpressionConstraint
      (Whitespace " ")
      (KeywordGenerated "GENERATED")
      (Whitespace " ")
      (KeywordAlways "ALWAYS")
      (Whitespace " ")
      (KeywordAs "AS")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (BinaryExpression
          (Identifier "price")
          (Operator
            (Whitespace " ")
            (Star "*"))
          (Whitespace " ")
          (Identifier "qty"))
        (RParen ")"))
      (Whitespace " ")
      (KeywordVirtual "VIRTUAL")))
  (RParen ")"))"#
  );
}

/// Snowflake column COLLATE 'locale' constraint
#[test]
fn snowflake__create_table__column_collate__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (name VARCHAR(100) COLLATE 'en-ci')",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")")))
    (CollateConstraint
      (Whitespace " ")
      (KeywordCollate "COLLATE")
      (StringLiteral
        (Whitespace " ")
        (String "'en-ci'"))))
  (RParen ")"))"#
  );
}

/// Snowflake column MASKING POLICY name [USING (cols)]
#[test]
fn snowflake__create_table__column_masking_policy__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT, email STRING MASKING POLICY mp_email USING (id, email))",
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
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "email")
    (DataType
      (Whitespace " ")
      (KeywordString "STRING"))
    (MaskingPolicyConstraint
      (Whitespace " ")
      (KeywordMasking "MASKING")
      (Whitespace " ")
      (KeywordPolicy "POLICY")
      (Whitespace " ")
      (Identifier "mp_email")
      (Whitespace " ")
      (KeywordUsing "USING")
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "email")
      (RParen ")")))
  (RParen ")"))"#
  );
}

/// Snowflake column PROJECTION POLICY name
#[test]
fn snowflake__create_table__column_projection_policy__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT PROJECTION POLICY proj_pol)",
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
    (ProjectionPolicyConstraint
      (Whitespace " ")
      (KeywordProjection "PROJECTION")
      (Whitespace " ")
      (KeywordPolicy "POLICY")
      (Whitespace " ")
      (Identifier "proj_pol")))
  (RParen ")"))"#
  );
}

/// Snowflake column TAG (name = 'value')
#[test]
fn snowflake__create_table__column_tag__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT TAG (sensitivity = 'pii'))",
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
    (TagConstraint
      (Whitespace " ")
      (KeywordTag "TAG")
      (Whitespace " ")
      (LParen "(")
      (Identifier "sensitivity")
      (Whitespace " ")
      (Eq "=")
      (StringLiteral
        (Whitespace " ")
        (String "'pii'"))
      (RParen ")")))
  (RParen ")"))"#
  );
}

/// Snowflake CREATE TABLE ... WITH ROW ACCESS POLICY name ON (cols)
#[test]
fn snowflake__create_table__row_access_policy__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT) WITH ROW ACCESS POLICY rap ON (id)",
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
  (RowAccessPolicyProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordAccess "ACCESS")
    (Whitespace " ")
    (KeywordPolicy "POLICY")
    (Whitespace " ")
    (Identifier "rap")
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")")))"#
  );
}

/// Snowflake CREATE TABLE ... JOIN POLICY name
#[test]
fn snowflake__create_table__join_policy__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT) JOIN POLICY jp",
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
  (JoinPolicyProperty
    (Whitespace " ")
    (KeywordJoin "JOIN")
    (Whitespace " ")
    (KeywordPolicy "POLICY")
    (Whitespace " ")
    (Identifier "jp")))"#
  );
}

/// Snowflake CREATE TABLE ... AGGREGATION POLICY name
#[test]
fn snowflake__create_table__aggregation_policy__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT) AGGREGATION POLICY ap",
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
  (AggregationPolicyProperty
    (Whitespace " ")
    (Identifier "AGGREGATION")
    (Whitespace " ")
    (KeywordPolicy "POLICY")
    (Whitespace " ")
    (Identifier "ap")))"#
  );
}

/// Snowflake CREATE TABLE ... COPY TAGS
#[test]
fn snowflake__create_table__copy_tags__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT) COPY TAGS",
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
  (CopyTagsProperty
    (Whitespace " ")
    (KeywordCopy "COPY")
    (Whitespace " ")
    (Identifier "TAGS")))"#
  );
}

/// Snowflake CREATE TABLE ... CHANGE_TRACKING = TRUE
#[test]
fn snowflake__create_table__change_tracking__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT) CHANGE_TRACKING = TRUE",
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
  (TableKeyValueProperty
    (Whitespace " ")
    (Identifier "CHANGE_TRACKING")
    (Whitespace " ")
    (Eq "=")
    (BooleanLiteral
      (Whitespace " ")
      (KeywordTrue "TRUE"))))"#
  );
}

/// Snowflake CREATE TABLE ... ENABLE_SCHEMA_EVOLUTION = TRUE
#[test]
fn snowflake__create_table__enable_schema_evolution__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT) ENABLE_SCHEMA_EVOLUTION = TRUE",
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
  (TableKeyValueProperty
    (Whitespace " ")
    (Identifier "ENABLE_SCHEMA_EVOLUTION")
    (Whitespace " ")
    (Eq "=")
    (BooleanLiteral
      (Whitespace " ")
      (KeywordTrue "TRUE"))))"#
  );
}

/// Snowflake CREATE TABLE ... ERROR_LOGGING = TRUE
#[test]
fn snowflake__create_table__error_logging__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT) ERROR_LOGGING = TRUE",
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
  (TableKeyValueProperty
    (Whitespace " ")
    (Identifier "ERROR_LOGGING")
    (Whitespace " ")
    (Eq "=")
    (BooleanLiteral
      (Whitespace " ")
      (KeywordTrue "TRUE"))))"#
  );
}
