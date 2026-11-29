use crate::types::SyntaxKindSet;

use crate::OreqlSyntaxKind;
use OreqlSyntaxKind::*;

oreql_macros::dialect_config! {
  /// Top-level database object keywords that can follow `CREATE` / `ALTER` / `DROP`,
  /// e.g. `CREATE TABLE t ...`, `CREATE DATABASE db`, `CREATE STAGE s`
  pub struct TopLevelDatabaseObjectKeywordsConfig(SyntaxKindSet) = [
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
  ].into_iter().collect();

  /// All creatable/alterable object keywords (including table-level and schema-level objects),
  /// e.g. `CREATE INDEX ...`, `ALTER TABLE ... ADD COLUMN ...`, `ADD CONSTRAINT ...`
  pub struct DatabaseObjectKeywordsConfig(SyntaxKindSet) = fn(
    top_level_ddl_objects: &'a TopLevelDatabaseObjectKeywordsConfig =
      TopLevelDatabaseObjectKeywordsConfig::default(),
  ) {
    let mut set: SyntaxKindSet = [
      KeywordColumn,
      KeywordConstraint,
      KeywordForeignKey,
      KeywordFunction,
      KeywordIndex,
      KeywordProcedure,
      KeywordTrigger,
      KeywordType,
    ].into_iter().collect();
    set |= **top_level_ddl_objects;
    set
  };

  /// DML/DDL event keywords allowed in `CREATE TRIGGER ... BEFORE/AFTER <event>`,
  /// e.g. `CREATE TRIGGER t AFTER INSERT OR UPDATE ON tbl`
  pub struct TriggerEventKeywordsConfig(SyntaxKindSet) = [
    KeywordInsert,
    KeywordUpdate,
    KeywordDelete,
    KeywordTruncate,
  ].into_iter().collect();

  /// Keywords that can follow `ALTER` for alterable targets,
  /// e.g. `ALTER TABLE t ...`, `ALTER VIEW v ...`, `ALTER SESSION SET ...`
  pub struct AlterableObjectKeywordsConfig(SyntaxKindSet) = [
    KeywordIndex,
    KeywordTable,
    KeywordView,
    KeywordSession,
  ].into_iter().collect();
}
