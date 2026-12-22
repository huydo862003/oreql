use super::*;

/// ClickHouse ALTER TABLE DETACH PARTITION with yyyymm integer partition key
#[test]
fn clickhouse__ddl__alter_table__detach_partition_yyyymm__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t DETACH PARTITION 202401",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDetachPartitionClause
    (Whitespace " ")
    (KeywordDetach "DETACH")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (NumberLiteral
      (Whitespace " ")
      (Number "202401"))))"#
  );
}

/// ClickHouse ALTER TABLE ATTACH PARTITION with yyyymm integer partition key
#[test]
fn clickhouse__ddl__alter_table__attach_partition_yyyymm__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t ATTACH PARTITION 202401",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAttachPartitionClause
    (Whitespace " ")
    (KeywordAttach "ATTACH")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (NumberLiteral
      (Whitespace " ")
      (Number "202401"))))"#
  );
}

/// ClickHouse ALTER TABLE DETACH PARTITION
#[test]
fn clickhouse__alter_table__detach_partition__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t DETACH PARTITION 1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDetachPartitionClause
    (Whitespace " ")
    (KeywordDetach "DETACH")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}

/// ClickHouse ALTER TABLE DROP PARTITION
#[test]
fn clickhouse__alter_table__drop_partition__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t DROP PARTITION 1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropPartitionClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}

/// ClickHouse ALTER TABLE DROP PART
#[test]
fn clickhouse__alter_table__drop_part__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t DROP PART '20230101_1_1_0'",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropPartitionClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordPart "PART")
    (StringLiteral
      (Whitespace " ")
      (String "'20230101_1_1_0'"))))"#
  );
}

/// ClickHouse ALTER TABLE ATTACH PARTITION
#[test]
fn clickhouse__alter_table__attach_partition__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t ATTACH PARTITION 1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAttachPartitionClause
    (Whitespace " ")
    (KeywordAttach "ATTACH")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}

/// ClickHouse ALTER TABLE ATTACH PARTITION FROM
#[test]
fn clickhouse__alter_table__attach_partition_from__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t2 ATTACH PARTITION 1 FROM t1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t2")
  (AlterTableAttachPartitionClause
    (Whitespace " ")
    (KeywordAttach "ATTACH")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "t1")))"#
  );
}

/// ClickHouse ALTER TABLE REPLACE PARTITION FROM
#[test]
fn clickhouse__alter_table__replace_partition_from__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t2 REPLACE PARTITION 1 FROM t1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t2")
  (AlterTableReplacePartitionClause
    (Whitespace " ")
    (KeywordReplace "REPLACE")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "t1")))"#
  );
}

/// ClickHouse ALTER TABLE MOVE PARTITION TO DISK
#[test]
fn clickhouse__alter_table__move_partition_to_disk__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t MOVE PARTITION 1 TO DISK 'fast_ssd'",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableMovePartitionClause
    (Whitespace " ")
    (KeywordMove "MOVE")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (KeywordDisk "DISK")
    (StringLiteral
      (Whitespace " ")
      (String "'fast_ssd'"))))"#
  );
}

/// ClickHouse ALTER TABLE FREEZE PARTITION
#[test]
fn clickhouse__alter_table__freeze_partition__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t FREEZE PARTITION 1 WITH NAME 'backup'",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableFreezePartitionClause
    (Whitespace " ")
    (KeywordFreeze "FREEZE")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (Identifier "NAME")
    (Whitespace " ")
    (String "'backup'")))"#
  );
}

/// ClickHouse ALTER TABLE UNFREEZE WITH NAME
#[test]
fn clickhouse__alter_table__unfreeze_partition__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t UNFREEZE WITH NAME 'backup'",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableUnfreezePartitionClause
    (Whitespace " ")
    (KeywordUnfreeze "UNFREEZE")
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (Identifier "NAME")
    (Whitespace " ")
    (String "'backup'")))"#
  );
}

/// ClickHouse ALTER TABLE FETCH PARTITION FROM
#[test]
fn clickhouse__alter_table__fetch_partition__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t FETCH PARTITION 1 FROM '/clickhouse/tables/01'",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableFetchPartitionClause
    (Whitespace " ")
    (KeywordFetch "FETCH")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (String "'/clickhouse/tables/01'")))"#
  );
}

/// ClickHouse ALTER TABLE ADD INDEX
#[test]
fn clickhouse__alter_table__add_index__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t ADD INDEX idx col TYPE bloom_filter GRANULARITY 1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAddIndexClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "idx")
    (Whitespace " ")
    (Identifier "col")
    (Whitespace " ")
    (KeywordType "TYPE")
    (Whitespace " ")
    (Identifier "bloom_filter")
    (Whitespace " ")
    (KeywordGranularity "GRANULARITY")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}

/// ClickHouse ALTER TABLE DROP INDEX
#[test]
fn clickhouse__alter_table__drop_index__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t DROP INDEX idx",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropIndexClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "idx")))"#
  );
}

/// ClickHouse ALTER TABLE MATERIALIZE INDEX
#[test]
fn clickhouse__alter_table__materialize_index__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t MATERIALIZE INDEX idx IN PARTITION 1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableMaterializeIndexClause
    (Whitespace " ")
    (KeywordMaterialize "MATERIALIZE")
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "idx")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}

/// ClickHouse ALTER TABLE CLEAR INDEX IN PARTITION
#[test]
fn clickhouse__alter_table__clear_index_in_partition__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t CLEAR INDEX idx IN PARTITION 1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableClearIndexClause
    (Whitespace " ")
    (KeywordClear "CLEAR")
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "idx")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}

/// ClickHouse ALTER TABLE MODIFY QUERY SELECT ... (redefine materialized view query)
#[test]
fn clickhouse__alter_table__modify_query__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE mv MODIFY QUERY SELECT id FROM t",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "mv")
  (AlterTableMutationClause
    (Whitespace " ")
    (KeywordModify "MODIFY")
    (Whitespace " ")
    (KeywordQuery "QUERY")
    (SelectStatement
      (SelectClause
        (Whitespace " ")
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (Whitespace " ")
          (Identifier "id")))
      (FromClause
        (Whitespace " ")
        (KeywordFrom "FROM")
        (TableExpression
          (Whitespace " ")
          (Identifier "t"))))))"#
  );
}

/// ClickHouse ALTER TABLE MODIFY ORDER BY expr
#[test]
fn clickhouse__alter_table__modify_order_by__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t MODIFY ORDER BY id",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableMutationClause
    (Whitespace " ")
    (KeywordModify "MODIFY")
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (Whitespace " ")
    (Identifier "id")))"#
  );
}

/// ClickHouse ALTER TABLE MODIFY SAMPLE BY expr
#[test]
fn clickhouse__alter_table__modify_sample_by__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t MODIFY SAMPLE BY id",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableMutationClause
    (Whitespace " ")
    (KeywordModify "MODIFY")
    (Whitespace " ")
    (KeywordSample "SAMPLE")
    (Whitespace " ")
    (KeywordBy "BY")
    (Whitespace " ")
    (Identifier "id")))"#
  );
}

/// ClickHouse ALTER TABLE MODIFY TTL expr
#[test]
fn clickhouse__alter_table__modify_ttl__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t MODIFY TTL ts + INTERVAL 7 DAY",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableMutationClause
    (Whitespace " ")
    (KeywordModify "MODIFY")
    (Whitespace " ")
    (KeywordTtl "TTL")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "ts")
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (IntervalLiteral
        (Whitespace " ")
        (KeywordInterval "INTERVAL")
        (NumberLiteral
          (Whitespace " ")
          (Number "7"))
        (Whitespace " ")
        (Identifier "DAY")))))"#
  );
}

/// ClickHouse ALTER TABLE REMOVE TTL
#[test]
fn clickhouse__alter_table__remove_ttl__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t REMOVE TTL",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableMutationClause
    (Whitespace " ")
    (KeywordRemove "REMOVE")
    (Whitespace " ")
    (KeywordTtl "TTL")))"#
  );
}

/// ClickHouse ALTER TABLE MODIFY SETTINGS key = val
#[test]
fn clickhouse__alter_table__modify_settings__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t MODIFY SETTINGS index_granularity = 8192",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableMutationClause
    (Whitespace " ")
    (KeywordModify "MODIFY")
    (Whitespace " ")
    (KeywordSettings "SETTINGS")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "index_granularity")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "8192")))))"#
  );
}

/// ClickHouse ALTER TABLE ADD PROJECTION
#[test]
fn clickhouse__alter_table__add_projection__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t ADD PROJECTION p1 (SELECT id ORDER BY id)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAddProjectionClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordProjection "PROJECTION")
    (Whitespace " ")
    (Identifier "p1")
    (SubqueryExpression
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (SelectExpressionList
            (Whitespace " ")
            (Identifier "id")))
        (OrderByClause
          (Whitespace " ")
          (KeywordOrderBy "ORDER BY")
          (OrderedExpression
            (Whitespace " ")
            (Identifier "id"))))
      (RParen ")"))))"#
  );
}

/// ClickHouse ALTER TABLE DROP PROJECTION
#[test]
fn clickhouse__alter_table__drop_projection__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t DROP PROJECTION IF EXISTS p1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropProjectionClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordProjection "PROJECTION")
    (IfExistsClause
      (Whitespace " ")
      (KeywordIf "IF")
      (Whitespace " ")
      (KeywordExists "EXISTS"))
    (Whitespace " ")
    (Identifier "p1")))"#
  );
}

/// ClickHouse ALTER TABLE MATERIALIZE PROJECTION
#[test]
fn clickhouse__alter_table__materialize_projection__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t MATERIALIZE PROJECTION p1 IN PARTITION 1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableMaterializeProjectionClause
    (Whitespace " ")
    (KeywordMaterialize "MATERIALIZE")
    (Whitespace " ")
    (KeywordProjection "PROJECTION")
    (Whitespace " ")
    (Identifier "p1")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}

/// ClickHouse ALTER TABLE CLEAR PROJECTION
#[test]
fn clickhouse__alter_table__clear_projection__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t CLEAR PROJECTION p1 IN PARTITION 1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableClearProjectionClause
    (Whitespace " ")
    (KeywordClear "CLEAR")
    (Whitespace " ")
    (KeywordProjection "PROJECTION")
    (Whitespace " ")
    (Identifier "p1")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}

/// ClickHouse ALTER TABLE ADD STATISTICS col TYPE stat_type
#[test]
fn clickhouse__alter_table__add_statistics__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t ADD STATISTICS col TYPE tdigest",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAddStatisticsClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordStatistics "STATISTICS")
    (Whitespace " ")
    (Identifier "col")
    (Whitespace " ")
    (KeywordType "TYPE")
    (Whitespace " ")
    (Identifier "tdigest")))"#
  );
}

/// ClickHouse ALTER TABLE MODIFY STATISTICS col TYPE stat_type
#[test]
fn clickhouse__alter_table__modify_statistics__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t MODIFY STATISTICS col TYPE tdigest",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableModifyStatisticsClause
    (Whitespace " ")
    (KeywordModify "MODIFY")
    (Whitespace " ")
    (KeywordStatistics "STATISTICS")
    (Whitespace " ")
    (Identifier "col")
    (Whitespace " ")
    (KeywordType "TYPE")
    (Whitespace " ")
    (Identifier "tdigest")))"#
  );
}

/// ClickHouse ALTER TABLE DROP STATISTICS IF EXISTS col
#[test]
fn clickhouse__alter_table__drop_statistics__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t DROP STATISTICS IF EXISTS col",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropStatisticsClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordStatistics "STATISTICS")
    (IfExistsClause
      (Whitespace " ")
      (KeywordIf "IF")
      (Whitespace " ")
      (KeywordExists "EXISTS"))
    (Whitespace " ")
    (Identifier "col")))"#
  );
}

/// ClickHouse ALTER TABLE CLEAR STATISTICS col IN PARTITION expr
#[test]
fn clickhouse__alter_table__clear_statistics__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t CLEAR STATISTICS col IN PARTITION 1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableClearStatisticsClause
    (Whitespace " ")
    (KeywordClear "CLEAR")
    (Whitespace " ")
    (KeywordStatistics "STATISTICS")
    (Whitespace " ")
    (Identifier "col")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}

/// ClickHouse ALTER TABLE MATERIALIZE STATISTICS col IN PARTITION expr
#[test]
fn clickhouse__alter_table__materialize_statistics__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t MATERIALIZE STATISTICS col IN PARTITION 1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableMaterializeStatisticsClause
    (Whitespace " ")
    (KeywordMaterialize "MATERIALIZE")
    (Whitespace " ")
    (KeywordStatistics "STATISTICS")
    (Whitespace " ")
    (Identifier "col")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}

/// ClickHouse ALTER TABLE RESET SETTINGS key
#[test]
fn clickhouse__alter_table__reset_settings__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t RESET SETTINGS index_granularity",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableMutationClause
    (Whitespace " ")
    (KeywordReset "RESET")
    (Whitespace " ")
    (KeywordSettings "SETTINGS")
    (Whitespace " ")
    (Identifier "index_granularity")))"#
  );
}
