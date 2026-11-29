use std::collections::HashSet;

use crate::OreqlSyntaxKind;
use OreqlSyntaxKind::*;

oreql_macros::dialect_config! {
  /// Top-level database object keywords that can follow `CREATE` / `ALTER` / `DROP`,
  /// e.g. `CREATE TABLE t ...`, `CREATE DATABASE db`, `CREATE STAGE s`
  pub struct TopLevelDatabaseObjectKeywordsConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    // Core SQL
    KeywordDatabase,
    KeywordSchema,
    KeywordSequence,
    KeywordTable,
    KeywordView,
    // Snowflake & Cloud Warehouses
    KeywordFileFormat,
    KeywordModel,
    KeywordNamespace,
    KeywordSemanticView,
    KeywordStage,
    KeywordStorageIntegration,
    KeywordStreamlit,
    KeywordTag,
    KeywordWarehouse,
    // ClickHouse & Streaming
    KeywordDictionary,
    KeywordSink,
    KeywordSource,
  ]);

  /// All creatable/alterable object keywords (including table-level and schema-level objects),
  /// e.g. `CREATE INDEX ...`, `ALTER TABLE ... ADD COLUMN ...`, `ADD CONSTRAINT ...`
  pub struct DatabaseObjectKeywordsConfig(HashSet<OreqlSyntaxKind>) = fn(
    top_level_ddl_objects: &'a TopLevelDatabaseObjectKeywordsConfig =
      TopLevelDatabaseObjectKeywordsConfig::default(),
  ) {
    let mut set = HashSet::from([
      KeywordColumn,
      KeywordConstraint,
      KeywordForeignKey,
      KeywordFunction,
      KeywordIndex,
      KeywordProcedure,
      KeywordTrigger,
      KeywordType,
    ]);
    set.extend(top_level_ddl_objects.iter().copied());
    set
  };

  /// DML/DDL event keywords allowed in `CREATE TRIGGER ... BEFORE/AFTER <event>`,
  /// e.g. `CREATE TRIGGER t AFTER INSERT OR UPDATE ON tbl`
  pub struct TriggerEventKeywordsConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordInsert,
    KeywordUpdate,
    KeywordDelete,
    KeywordTruncate,
  ]);

  /// Keywords that can follow `ALTER` for alterable targets,
  /// e.g. `ALTER TABLE t ...`, `ALTER VIEW v ...`, `ALTER SESSION SET ...`
  pub struct AlterableObjectKeywordsConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordIndex,
    KeywordTable,
    KeywordView,
    KeywordSession,
  ]);
}
