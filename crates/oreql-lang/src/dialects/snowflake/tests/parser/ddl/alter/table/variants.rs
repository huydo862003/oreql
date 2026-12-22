use super::*;

/// Snowflake ALTER TABLE ALTER COLUMN DROP NOT NULL
#[test]
fn snowflake__alter_table__alter_column_drop_not_null__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t ALTER COLUMN c DROP NOT NULL",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "c")
    (AlterColumnDropNotNull
      (Whitespace " ")
      (KeywordDrop "DROP")
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL"))))"#
  );
}

/// Snowflake ALTER TABLE SWAP WITH other_table
#[test]
fn snowflake__alter_table__swap_with__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t SWAP WITH t2",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableSwapWithClause
    (Whitespace " ")
    (KeywordSwap "SWAP")
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (Identifier "t2")))"#
  );
}

/// Snowflake ALTER TABLE MODIFY COLUMN col COMMENT
#[test]
fn snowflake__alter_table__modify_column_comment__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t MODIFY COLUMN c COMMENT 'text'",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordModify "MODIFY")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "c")
    (AlterColumnComment
      (Whitespace " ")
      (KeywordComment "COMMENT")
      (StringLiteral
        (Whitespace " ")
        (String "'text'")))))"#
  );
}

/// Snowflake `ALTER TABLE t CLUSTER BY (col1, col2)`: multi-column tuple
#[test]
fn snowflake__ddl__alter_table__cluster_by_multi_column__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t CLUSTER BY (col1, col2)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (ClusterByProperty
    (Whitespace " ")
    (KeywordClusterBy "CLUSTER BY")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "col1")
      (Comma ",")
      (Whitespace " ")
      (Identifier "col2")
      (RParen ")"))))"#
  );
}

/// Snowflake ALTER TABLE cluster key management
#[test]
fn snowflake__alter_table__cluster_key_ops__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t CLUSTER BY AUTO",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (ClusterByProperty
    (Whitespace " ")
    (KeywordClusterBy "CLUSTER BY")
    (Whitespace " ")
    (Identifier "AUTO")))"#
  );
}

/// Snowflake ALTER TABLE SET CHANGE_TRACKING / COMMENT
#[test]
fn snowflake__alter_table__set_properties__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t SET CHANGE_TRACKING = TRUE",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordSet "SET")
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

/// Snowflake ALTER TABLE column and constraint operations
#[test]
fn snowflake__alter_table__column_ops__should_parse() {
  // DROP COLUMN
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t DROP COLUMN c",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropColumnClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "c")))"#
  );
  // RENAME COLUMN
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t RENAME COLUMN old TO new",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableRenameColumnClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "old")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new")))"#
  );
  // MODIFY COLUMN TYPE
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t MODIFY COLUMN c TYPE VARCHAR(100)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordModify "MODIFY")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "c")
    (AlterColumnType
      (Whitespace " ")
      (KeywordType "TYPE")
      (DataType
        (Whitespace " ")
        (KeywordVarchar "VARCHAR")
        (DataTypeParameter
          (LParen "(")
          (NumberLiteral
            (Number "100"))
          (RParen ")"))))))"#
  );
}

/// Snowflake ALTER TABLE ADD/DROP CONSTRAINT
#[test]
fn snowflake__alter_table__constraint_ops__should_parse() {
  // ADD CONSTRAINT PRIMARY KEY
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t ADD CONSTRAINT pk PRIMARY KEY (id)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (AlterTableAddConstraintClause
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "pk")
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "id"))
      (RParen ")"))))"#
  );
  // DROP CONSTRAINT
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t DROP CONSTRAINT pk",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropConstraintClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "pk")))"#
  );
}

/// Snowflake ALTER TABLE Snowflake-specific: CLUSTER BY, SET DATA_RETENTION_TIME_IN_DAYS
#[test]
fn snowflake__alter_table__snowflake_specific__should_parse() {
  // CLUSTER BY
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t CLUSTER BY (id)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (ClusterByProperty
    (Whitespace " ")
    (KeywordClusterBy "CLUSTER BY")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")"))))"#
  );
  // SET DATA_RETENTION_TIME_IN_DAYS
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t SET DATA_RETENTION_TIME_IN_DAYS = 7",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordSet "SET")
  (DataRetentionTimeProperty
    (Whitespace " ")
    (KeywordDataRetentionTimeInDays "DATA_RETENTION_TIME_IN_DAYS")
    (Whitespace " ")
    (Eq "=")
    (NumberLiteral
      (Whitespace " ")
      (Number "7"))))"#
  );
}
/// Snowflake ALTER TABLE RENAME TO, ALTER COLUMN SET/DROP DEFAULT, SET NOT NULL
#[test]
fn snowflake__alter_table__rename_and_alter_column__should_parse() {
  // RENAME TO
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t RENAME TO new_name",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_name")))"#
  );
  // ALTER COLUMN SET DEFAULT
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t ALTER COLUMN c SET DEFAULT 0",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "c")
    (AlterColumnSetDefault
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))))"#
  );
  // ALTER COLUMN DROP DEFAULT
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t ALTER COLUMN c DROP DEFAULT",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "c")
    (AlterColumnDropDefault
      (Whitespace " ")
      (KeywordDrop "DROP")
      (Whitespace " ")
      (KeywordDefault "DEFAULT"))))"#
  );
  // ALTER COLUMN SET NOT NULL
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t ALTER COLUMN c SET NOT NULL",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "c")
    (AlterColumnSetNotNull
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL"))))"#
  );
}

/// Snowflake ALTER TABLE ... SUSPEND RECLUSTER
#[test]
fn snowflake__alter_table__suspend_recluster__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t SUSPEND RECLUSTER",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableReclusterAction
    (Whitespace " ")
    (KeywordSuspend "SUSPEND")
    (Whitespace " ")
    (Identifier "RECLUSTER")))"#
  );
}

/// Snowflake ALTER TABLE ... RESUME RECLUSTER
#[test]
fn snowflake__alter_table__resume_recluster__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t RESUME RECLUSTER",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableReclusterAction
    (Whitespace " ")
    (KeywordResume "RESUME")
    (Whitespace " ")
    (Identifier "RECLUSTER")))"#
  );
}

/// Snowflake ALTER TABLE ... DROP CLUSTERING KEY
#[test]
fn snowflake__alter_table__drop_clustering_key__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t DROP CLUSTERING KEY",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableReclusterAction
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (Identifier "CLUSTERING")
    (Whitespace " ")
    (KeywordKey "KEY")))"#
  );
}

/// Snowflake ALTER TABLE ... UNSET COMMENT
#[test]
fn snowflake__alter_table__unset_comment__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t UNSET COMMENT",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableUnsetAction
    (Whitespace " ")
    (KeywordUnset "UNSET")
    (Whitespace " ")
    (KeywordComment "COMMENT")))"#
  );
}

/// Snowflake ALTER TABLE ... ADD ROW ACCESS POLICY name ON (col)
#[test]
fn snowflake__alter_table__add_row_access_policy__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t ADD ROW ACCESS POLICY rap ON (id)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAddRowAccessPolicyAction
    (Whitespace " ")
    (KeywordAdd "ADD")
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

/// Snowflake ALTER TABLE ... DROP ROW ACCESS POLICY name
#[test]
fn snowflake__alter_table__drop_row_access_policy__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t DROP ROW ACCESS POLICY rap",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropRowAccessPolicyAction
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordAccess "ACCESS")
    (Whitespace " ")
    (KeywordPolicy "POLICY")
    (Whitespace " ")
    (Identifier "rap")))"#
  );
}

/// Snowflake ALTER TABLE ... SET TAG name = val
#[test]
fn snowflake__alter_table__set_tag__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t SET TAG my_tag = 'value'",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableTagAction
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordTag "TAG")
    (Whitespace " ")
    (Identifier "my_tag")
    (Whitespace " ")
    (Eq "=")
    (StringLiteral
      (Whitespace " ")
      (String "'value'"))))"#
  );
}

/// Snowflake ALTER TABLE ... UNSET TAG name
#[test]
fn snowflake__alter_table__unset_tag__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t UNSET TAG my_tag",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableTagAction
    (Whitespace " ")
    (KeywordUnset "UNSET")
    (Whitespace " ")
    (KeywordTag "TAG")
    (Whitespace " ")
    (Identifier "my_tag")))"#
  );
}

/// Snowflake ALTER TABLE ... ADD SEARCH OPTIMIZATION
#[test]
fn snowflake__alter_table__add_search_optimization__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t ADD SEARCH OPTIMIZATION",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableSearchOptimizationAction
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordSearch "SEARCH")
    (Whitespace " ")
    (Identifier "OPTIMIZATION")))"#
  );
}

/// Snowflake ALTER TABLE ... DROP SEARCH OPTIMIZATION
#[test]
fn snowflake__alter_table__drop_search_optimization__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t DROP SEARCH OPTIMIZATION",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableSearchOptimizationAction
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordSearch "SEARCH")
    (Whitespace " ")
    (Identifier "OPTIMIZATION")))"#
  );
}

/// Snowflake ALTER TABLE ... MODIFY COLUMN col SET MASKING POLICY name
#[test]
fn snowflake__alter_table__modify_column_set_masking_policy__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t MODIFY COLUMN c SET MASKING POLICY mp",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordModify "MODIFY")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "c")
    (AlterColumnSetMaskingPolicy
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (KeywordMasking "MASKING")
      (Whitespace " ")
      (KeywordPolicy "POLICY")
      (Whitespace " ")
      (Identifier "mp"))))"#
  );
}

/// Snowflake ALTER TABLE ... MODIFY COLUMN col UNSET MASKING POLICY
#[test]
fn snowflake__alter_table__modify_column_unset_masking_policy__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t MODIFY COLUMN c UNSET MASKING POLICY",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordModify "MODIFY")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "c")
    (AlterColumnUnsetMaskingPolicy
      (Whitespace " ")
      (KeywordUnset "UNSET")
      (Whitespace " ")
      (KeywordMasking "MASKING")
      (Whitespace " ")
      (KeywordPolicy "POLICY"))))"#
  );
}

/// Snowflake ALTER TABLE ... DROP CONSTRAINT name
#[test]
fn snowflake__alter_table__drop_constraint__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t DROP CONSTRAINT fk1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropConstraintClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "fk1")))"#
  );
}

/// Snowflake ALTER TABLE ... RENAME CONSTRAINT old TO new
#[test]
fn snowflake__alter_table__rename_constraint__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t RENAME CONSTRAINT old_fk TO new_fk",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (RenameConstraintClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "old_fk")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_fk")))"#
  );
}

/// Snowflake ALTER TABLE ... MODIFY CONSTRAINT name ENABLE
#[test]
fn snowflake__alter_table__modify_constraint_enable__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t MODIFY CONSTRAINT fk1 ENABLE",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableModifyConstraintAction
    (Whitespace " ")
    (KeywordModify "MODIFY")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "fk1")
    (Whitespace " ")
    (Identifier "ENABLE")))"#
  );
}
