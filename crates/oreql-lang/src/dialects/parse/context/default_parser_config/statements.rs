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

  /// Keywords that can follow `CREATE` for creatable targets,
  /// e.g. `CREATE TABLE t ...`, `CREATE VIEW v ...`, `CREATE INDEX idx ...`
  pub struct CreatableObjectKeywordsConfig(SyntaxKindSet) = [
    KeywordDatabase,
    KeywordFunction,
    KeywordIndex,
    KeywordProcedure,
    KeywordSchema,
    KeywordSequence,
    KeywordTable,
    KeywordTrigger,
    KeywordType,
    KeywordView,
  ].into_iter().collect();

  /// Keywords that can follow `ALTER` for alterable targets,
  /// e.g. `ALTER TABLE t ...`, `ALTER VIEW v ...`, `ALTER SESSION SET ...`
  pub struct AlterableObjectKeywordsConfig(SyntaxKindSet) = [
    KeywordIndex,
    KeywordTable,
    KeywordView,
    KeywordSession,
  ].into_iter().collect();

  /// DDL statement keywords, e.g. `CREATE`, `ALTER`, `DROP`, `TRUNCATE`, `RENAME`
  pub struct DdlKeywordsConfig(SyntaxKindSet) = [
    KeywordCreate,
    KeywordAlter,
    KeywordDrop,
    KeywordTruncate,
    KeywordRename,
  ].into_iter().collect();

  /// DML statement keywords, e.g. `INSERT`, `UPDATE`, `DELETE`, `MERGE`, `SELECT`
  pub struct DmlKeywordsConfig(SyntaxKindSet) = [
    KeywordInsert,
    KeywordUpdate,
    KeywordDelete,
    KeywordMerge,
    KeywordSelect,
    KeywordWith,
    KeywordValues,
    KeywordFrom,
  ].into_iter().collect();

  /// DCL statement keywords, e.g. `GRANT`, `REVOKE`
  pub struct DclKeywordsConfig(SyntaxKindSet) = [
    KeywordGrant,
    KeywordRevoke,
  ].into_iter().collect();

  /// TCL (transaction control) statement keywords, e.g. `BEGIN`, `COMMIT`, `ROLLBACK`
  pub struct TclKeywordsConfig(SyntaxKindSet) = [
    KeywordBegin,
    KeywordCommit,
    KeywordRollback,
  ].into_iter().collect();

  /// Utility / command statement keywords, e.g. `EXECUTE`, `FETCH`, `SHOW`
  pub struct CommandKeywordsConfig(SyntaxKindSet) = [
    KeywordCommand,
    KeywordExecute,
    KeywordFetch,
    KeywordShow,
  ].into_iter().collect();
}
