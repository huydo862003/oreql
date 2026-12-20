mod context;
pub mod parser_config;
pub mod prec;
pub mod tokenizer_config;

#[cfg(test)]
mod tests;

use crate::{OreqlString, OreqlStringPool, OreqlSyntaxKind, OreqlSyntaxTree};

pub use context::tokenize::{
  PeekResult, SkipTriviaConfig, TokenizeBlockCommentConfig, TokenizeHeredocStringConfig,
  TokenizeIdentifierConfig, TokenizeInlineCommentConfig, TokenizeOperatorConfig,
  TokenizePrefixedStringConfig, TokenizeQuotedIdentifierConfig, TokenizeStringConfig,
  TokenizeVariableConfig,
};
pub use context::{
  AnalyzeConfig, ColumnConstraintConfig, ColumnConstraintValue, ColumnGeneratedConstraintConfig,
  CommentConfig, CreateTableConfig, CreateTableSchemaConfig, DataTypeConfig, DeleteConfig,
  DmlQueryConfig, ExpressionConfig, FromTablesConfig, IdentifierConfig, InsertConfig,
  JsonPathTokenizeConfig, KeyConstraintConfig, KeyConstraintFeatures, KillConfig, LoadConfig,
  MergeConfig, ObjectHandlerConfig, ObjectTargetKind, ParserContext, PragmaConfig, PropertyEqMode,
  PropertyValueKind, SelectConfig, SelectItemConfig, SetConfig, ShowConfig, TableExpressionConfig,
  TablePropertyConfig, UpdateConfig, VacuumConfig, WithClauseConfig, WithStatementConfig,
};
pub use parser_config::DialectParserConfig;
pub use tokenizer_config::DialectTokenizerConfig;

/// Default base dialect with unmodified parser and tokenizer configs
pub struct BaseDialect;
impl DialectParser for BaseDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    static CONFIG: std::sync::LazyLock<DialectTokenizerConfig<BaseDialect>> =
      std::sync::LazyLock::new(DialectTokenizerConfig::default);
    &CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    static CONFIG: std::sync::LazyLock<DialectParserConfig<BaseDialect>> =
      std::sync::LazyLock::new(DialectParserConfig::default);
    &CONFIG
  }
}

/// Dialect customization trait exposing backbone parsing hooks and tokenizers
///
/// Backbone hooks are overridable structural parse points; leaf handlers are wired through [`DialectParserConfig`]
pub trait DialectParser: Sized + 'static {
  /* Config */

  /// Return the dialect's tokenizer config instantiated for `Self`
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self>;

  /// Return the dialect's parser config instantiated for `Self`
  fn parser_config() -> &'static DialectParserConfig<Self>;

  /* Entrypoint - Don't override */
  #[inline]
  fn parse<'a>(string_pool: &'a OreqlStringPool<'a>) -> OreqlSyntaxTree {
    ParserContext::new(string_pool).parse::<Self>()
  }

  /* Parser methods - override to customize dialect behavior */

  /// Parse a single SQL statement, e.g `SELECT ...`, `CREATE TABLE ...`, `INSERT INTO ...`
  #[inline]
  fn parse_statement(context: &mut ParserContext<'_>) {
    context.parse_statement::<Self>(&Self::parser_config().statements);
  }

  /// Parse a `CREATE ...` DDL statement, e.g `CREATE TABLE t (...)`, `CREATE VIEW v AS ...`
  #[inline]
  fn parse_create(context: &mut ParserContext<'_>) {
    context.parse_create::<Self>(&Self::parser_config().creatable_objects);
  }

  /// Parse `CREATE [1] TABLE [2] name [3] { schema | [AS] query | LIKE | CLONE | COPY } [4]`
  #[inline]
  fn parse_create_table(context: &mut ParserContext<'_>) {
    let config = Self::parser_config();
    context.parse_create_table::<Self>(&CreateTableConfig {
      ctas_support: config.ctas_support,
      as_clauses: &config.create_table_as_clauses,
    });
  }

  /// Parse prefix modifiers before `TABLE`, e.g `OR REPLACE GLOBAL TEMPORARY`
  #[inline]
  fn parse_create_table_prefix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_table_prefix_modifier::<Self>(
      &Self::parser_config().create_table_prefix_modifiers,
    );
  }

  /// Parse postfix modifiers after `TABLE`, e.g `IF NOT EXISTS`
  #[inline]
  fn parse_create_table_postfix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_table_postfix_modifier::<Self>(
      &Self::parser_config().create_table_postfix_modifiers,
    );
  }

  /// Schema path: `(columns)`
  #[inline]
  fn parse_create_table_schema(context: &mut ParserContext<'_>) {
    let config = Self::parser_config();
    context.parse_create_table_schema::<Self>(&CreateTableSchemaConfig {
      ctas_support: config.ctas_support,
      as_clauses: &config.create_table_as_clauses,
      table_constraints: &config.table_constraints,
    });
  }

  /// Parse a column definition in a non-CTAS `CREATE TABLE (...)`, e.g `id INT NOT NULL PRIMARY KEY`
  #[inline]
  fn parse_non_cta_column_definition(context: &mut ParserContext<'_>) {
    context.parse_non_cta_column_definition::<Self>();
  }

  /// Parse a column definition in a CTAS `CREATE TABLE (...) AS ...`, where the data type is optional
  #[inline]
  fn parse_cta_column_definition(context: &mut ParserContext<'_>) {
    context.parse_cta_column_definition::<Self>(&Self::parser_config().column_constraints);
  }

  /// Parse all column-level constraints using the dialect's column constraint dispatch table
  #[inline]
  fn parse_column_constraints(context: &mut ParserContext<'_>) {
    context.parse_column_constraints::<Self>(&Self::parser_config().column_constraints);
  }

  /// CTAS / copy / typed / partition-of path: dispatches against `create_table_as_clauses`
  #[inline]
  fn parse_create_table_as(context: &mut ParserContext<'_>) {
    context.parse_create_table_as::<Self>(&Self::parser_config().create_table_as_clauses);
  }

  /// Post-name properties (shared, before dispatch)
  #[inline]
  fn parse_create_table_post_name(context: &mut ParserContext<'_>) {
    context.parse_create_table_post_name::<Self>(
      &Self::parser_config().create_table_post_name_properties,
    );
  }

  /// Post-schema properties, e.g `WITH(...)`, `ENGINE=InnoDB`, `INDEX(...)`
  #[inline]
  fn parse_create_table_post_schema(context: &mut ParserContext<'_>) {
    context.parse_create_table_post_schema::<Self>(
      &Self::parser_config().create_table_post_schema_properties,
    );
  }

  /// Post-AS properties (between `AS` and the query)
  #[inline]
  fn parse_create_table_post_as(context: &mut ParserContext<'_>) {
    context
      .parse_create_table_post_as::<Self>(&Self::parser_config().create_table_post_as_properties);
  }

  /// Post-body properties (shared, after dispatch), e.g `PARTITION BY`, `CLUSTER BY`
  #[inline]
  fn parse_create_table_post_body(context: &mut ParserContext<'_>) {
    context.parse_create_table_post_body::<Self>(
      &Self::parser_config().create_table_post_body_properties,
    );
  }

  /// Parse a `CREATE VIEW ...` DDL statement, e.g `CREATE VIEW v AS SELECT 1`
  #[inline]
  fn parse_create_view(context: &mut ParserContext<'_>) {
    context.parse_create_view::<Self>();
  }

  /// Parse prefix modifiers before `VIEW`, e.g `OR REPLACE`, `TEMP`
  #[inline]
  fn parse_create_view_prefix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_view_prefix_modifier::<Self>(
      &Self::parser_config().create_view_prefix_modifiers,
    );
  }

  /// Parse postfix modifiers after `VIEW`, e.g `IF NOT EXISTS`
  #[inline]
  fn parse_create_view_postfix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_view_postfix_modifier::<Self>(
      &Self::parser_config().create_view_postfix_modifiers,
    );
  }

  /// Parse post-name / pre-`AS` properties for `CREATE VIEW`, e.g `WITH (...)`, `OPTIONS (...)`, `COMMENT '...'`
  #[inline]
  fn parse_create_view_post_name(context: &mut ParserContext<'_>) {
    context
      .parse_create_view_post_name::<Self>(&Self::parser_config().create_view_post_name_properties);
  }

  /// Parse post-body properties for `CREATE VIEW`, e.g `WITH CHECK OPTION`
  #[inline]
  fn parse_create_view_post_body(context: &mut ParserContext<'_>) {
    context
      .parse_create_view_post_body::<Self>(&Self::parser_config().create_view_post_body_properties);
  }

  /// Parse a `CREATE INDEX ...` DDL statement, e.g `CREATE INDEX idx ON t (col)`
  #[inline]
  fn parse_create_index(context: &mut ParserContext<'_>) {
    context.parse_create_index::<Self>();
  }

  /// Parse prefix modifiers before `INDEX`, e.g `UNIQUE`, `FULLTEXT`
  #[inline]
  fn parse_create_index_prefix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_index_prefix_modifier::<Self>(
      &Self::parser_config().create_index_prefix_modifiers,
    );
  }

  /// Parse postfix modifiers after `INDEX`, e.g `CONCURRENTLY`, `IF NOT EXISTS`
  #[inline]
  fn parse_create_index_postfix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_index_postfix_modifier::<Self>(
      &Self::parser_config().create_index_postfix_modifiers,
    );
  }

  /// Parse post-name / pre-`ON` properties for `CREATE INDEX`, e.g MySQL `USING method`
  #[inline]
  fn parse_create_index_post_name(context: &mut ParserContext<'_>) {
    context.parse_create_index_post_name::<Self>(
      &Self::parser_config().create_index_post_name_properties,
    );
  }

  /// Parse post-`ON table` / pre-column-list properties for `CREATE INDEX`, e.g PostgreSQL `USING method`
  #[inline]
  fn parse_create_index_post_on(context: &mut ParserContext<'_>) {
    context
      .parse_create_index_post_on::<Self>(&Self::parser_config().create_index_post_on_properties);
  }

  /// Parse post-body properties for `CREATE INDEX`, e.g `WHERE`, `INCLUDE`, `USING`
  #[inline]
  fn parse_create_index_post_body(context: &mut ParserContext<'_>) {
    context.parse_create_index_post_body::<Self>(
      &Self::parser_config().create_index_post_body_properties,
    );
  }

  /// Parse dialect-specific post-column modifier in `CREATE INDEX` after `COLLATE` and before `ASC`/`DESC` (e.g PostgreSQL operator class)
  #[inline]
  fn parse_create_index_post_column(_context: &mut ParserContext<'_>) {}

  /// Parse a `CREATE DATABASE ...` DDL statement, e.g `CREATE DATABASE db`
  #[inline]
  fn parse_create_database(context: &mut ParserContext<'_>) {
    context.parse_create_database::<Self>();
  }

  /// Parse prefix modifiers before `DATABASE`, e.g `OR REPLACE`, `TRANSIENT`
  #[inline]
  fn parse_create_database_prefix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_database_prefix_modifier::<Self>(
      &Self::parser_config().create_database_prefix_modifiers,
    );
  }

  /// Parse postfix modifiers after `DATABASE`, e.g `IF NOT EXISTS`
  #[inline]
  fn parse_create_database_postfix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_database_postfix_modifier::<Self>(
      &Self::parser_config().create_database_postfix_modifiers,
    );
  }

  /// Parse post-name properties for `CREATE DATABASE`
  #[inline]
  fn parse_create_database_properties(context: &mut ParserContext<'_>) {
    context
      .parse_create_database_properties::<Self>(&Self::parser_config().create_database_properties);
  }

  /// Parse a `CREATE SCHEMA ...` DDL statement, e.g `CREATE SCHEMA s`
  #[inline]
  fn parse_create_schema(context: &mut ParserContext<'_>) {
    context.parse_create_schema::<Self>();
  }

  /// Parse prefix modifiers before `SCHEMA`, e.g `OR REPLACE`, `TRANSIENT`
  #[inline]
  fn parse_create_schema_prefix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_schema_prefix_modifier::<Self>(
      &Self::parser_config().create_schema_prefix_modifiers,
    );
  }

  /// Parse postfix modifiers after `SCHEMA`, e.g `IF NOT EXISTS`
  #[inline]
  fn parse_create_schema_postfix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_schema_postfix_modifier::<Self>(
      &Self::parser_config().create_schema_postfix_modifiers,
    );
  }

  /// Parse post-name properties for `CREATE SCHEMA`
  #[inline]
  fn parse_create_schema_properties(context: &mut ParserContext<'_>) {
    context.parse_create_schema_properties::<Self>(&Self::parser_config().create_schema_properties);
  }

  /// Parse a `CREATE SEQUENCE ...` DDL statement, e.g `CREATE SEQUENCE seq START WITH 1`
  #[inline]
  fn parse_create_sequence(context: &mut ParserContext<'_>) {
    context.parse_create_sequence::<Self>();
  }

  /// Parse prefix modifiers before `SEQUENCE`, e.g `OR REPLACE`, `TEMP`, `UNLOGGED`
  #[inline]
  fn parse_create_sequence_prefix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_sequence_prefix_modifier::<Self>(
      &Self::parser_config().create_sequence_prefix_modifiers,
    );
  }

  /// Parse postfix modifiers after `SEQUENCE`, e.g `IF NOT EXISTS`
  #[inline]
  fn parse_create_sequence_postfix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_sequence_postfix_modifier::<Self>(
      &Self::parser_config().create_sequence_postfix_modifiers,
    );
  }

  /// Parse sequence properties, e.g `AS BIGINT`, `START WITH 1`, `CACHE 20`
  #[inline]
  fn parse_create_sequence_properties(context: &mut ParserContext<'_>) {
    context
      .parse_create_sequence_properties::<Self>(&Self::parser_config().create_sequence_properties);
  }

  /// Parse a `CREATE FUNCTION ...` DDL statement, e.g `CREATE FUNCTION f() RETURNS INT`
  #[inline]
  fn parse_create_function(context: &mut ParserContext<'_>) {
    context.parse_create_function::<Self>();
  }

  /// Parse prefix modifiers before `FUNCTION`, e.g `OR REPLACE`
  #[inline]
  fn parse_create_function_prefix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_routine_prefix_modifier::<Self>(
      &Self::parser_config().create_routine_prefix_modifiers,
    );
  }

  /// Parse postfix modifiers after `FUNCTION`, e.g `IF NOT EXISTS`
  #[inline]
  fn parse_create_function_postfix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_routine_postfix_modifier::<Self>(
      &Self::parser_config().create_routine_postfix_modifiers,
    );
  }

  /// Parse post-params properties for `CREATE FUNCTION`, e.g `RETURNS type`, `LANGUAGE lang`
  #[inline]
  fn parse_create_function_properties(context: &mut ParserContext<'_>) {
    context
      .parse_create_routine_properties::<Self>(&Self::parser_config().create_function_properties);
  }

  /// Parse a `CREATE PROCEDURE ...` DDL statement, e.g `CREATE PROCEDURE p() BEGIN ... END`
  #[inline]
  fn parse_create_procedure(context: &mut ParserContext<'_>) {
    context.parse_create_procedure::<Self>();
  }

  /// Parse prefix modifiers before `PROCEDURE`, e.g `OR REPLACE`
  #[inline]
  fn parse_create_procedure_prefix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_routine_prefix_modifier::<Self>(
      &Self::parser_config().create_routine_prefix_modifiers,
    );
  }

  /// Parse postfix modifiers after `PROCEDURE`, e.g `IF NOT EXISTS`
  #[inline]
  fn parse_create_procedure_postfix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_routine_postfix_modifier::<Self>(
      &Self::parser_config().create_routine_postfix_modifiers,
    );
  }

  /// Parse post-params properties for `CREATE PROCEDURE`, e.g `LANGUAGE lang`, `AS body`
  #[inline]
  fn parse_create_procedure_properties(context: &mut ParserContext<'_>) {
    context
      .parse_create_routine_properties::<Self>(&Self::parser_config().create_procedure_properties);
  }

  /// Parse a `BEGIN ... END` block inside `CREATE PROCEDURE`, parsing statements until `END`
  #[inline]
  fn parse_procedure_begin_end_block(context: &mut ParserContext<'_>) {
    context.parse_procedure_begin_end_block::<Self>();
  }

  /// Parse a `CREATE PACKAGE ...` DDL statement, e.g `CREATE OR REPLACE PACKAGE pkg AS ... END pkg;`
  #[inline]
  fn parse_create_package(context: &mut ParserContext<'_>) {
    context.parse_create_package::<Self>();
  }

  /// Parse prefix modifiers before `PACKAGE`, e.g `OR REPLACE`
  #[inline]
  fn parse_create_package_prefix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_package_prefix_modifier::<Self>(
      &Self::parser_config().create_package_prefix_modifiers,
    );
  }

  /// Parse postfix modifiers after `PACKAGE`, e.g `BODY`, `IF NOT EXISTS`
  #[inline]
  fn parse_create_package_postfix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_package_postfix_modifier::<Self>(
      &Self::parser_config().create_package_postfix_modifiers,
    );
  }

  /// Parse post-name properties for `CREATE PACKAGE`
  #[inline]
  fn parse_create_package_post_name(context: &mut ParserContext<'_>) {
    context.parse_create_package_post_name::<Self>(
      &Self::parser_config().create_package_post_name_properties,
    );
  }

  /// Parse `CREATE PACKAGE` body items until `END`
  #[inline]
  fn parse_create_package_body(context: &mut ParserContext<'_>) {
    context.parse_create_package_body::<Self>(&Self::parser_config().create_package_items);
  }

  /// Parse a `CREATE TRIGGER ...` DDL statement, e.g `CREATE TRIGGER trg AFTER INSERT ON t`
  #[inline]
  fn parse_create_trigger(context: &mut ParserContext<'_>) {
    context.parse_create_trigger::<Self>();
  }

  /// Parse prefix modifiers before `TRIGGER`, e.g `OR REPLACE`, `CONSTRAINT`, `TEMP`
  #[inline]
  fn parse_create_trigger_prefix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_trigger_prefix_modifier::<Self>(
      &Self::parser_config().create_trigger_prefix_modifiers,
    );
  }

  /// Parse postfix modifiers after `TRIGGER`, e.g `IF NOT EXISTS`
  #[inline]
  fn parse_create_trigger_postfix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_trigger_postfix_modifier::<Self>(
      &Self::parser_config().create_trigger_postfix_modifiers,
    );
  }

  /// Parse post-name properties for `CREATE TRIGGER`, e.g timing and events
  #[inline]
  fn parse_create_trigger_post_name(context: &mut ParserContext<'_>) {
    context.parse_create_trigger_post_name::<Self>(
      &Self::parser_config().create_trigger_post_name_properties,
    );
  }

  /// Parse post-`ON table` properties for `CREATE TRIGGER`, e.g `REFERENCING`, `DEFERRABLE`
  #[inline]
  fn parse_create_trigger_post_on(context: &mut ParserContext<'_>) {
    context.parse_create_trigger_post_on::<Self>(
      &Self::parser_config().create_trigger_post_on_properties,
    );
  }

  /// Parse trigger body via dispatch table, e.g `EXECUTE FUNCTION ...`, `BEGIN ... END`, `AS BEGIN ... END`
  #[inline]
  fn parse_create_trigger_body(context: &mut ParserContext<'_>) {
    context.parse_create_trigger_body::<Self>(&Self::parser_config().create_trigger_body);
  }

  /// Parse a `CREATE TYPE ...` DDL statement, e.g `CREATE TYPE mood AS ENUM ('sad', 'happy')`
  #[inline]
  fn parse_create_type(context: &mut ParserContext<'_>) {
    context.parse_create_type::<Self>(&Self::parser_config().create_type_as_forms);
  }

  /// Parse prefix modifiers before `TYPE`, e.g `OR REPLACE`
  #[inline]
  fn parse_create_type_prefix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_type_prefix_modifier::<Self>(
      &Self::parser_config().create_type_prefix_modifiers,
    );
  }

  /// Parse postfix modifiers after `TYPE`, e.g `IF NOT EXISTS`
  #[inline]
  fn parse_create_type_postfix_modifier(context: &mut ParserContext<'_>) {
    context.parse_create_type_postfix_modifier::<Self>(
      &Self::parser_config().create_type_postfix_modifiers,
    );
  }

  /// Parse post-body properties for `CREATE TYPE`
  #[inline]
  fn parse_create_type_post_body(context: &mut ParserContext<'_>) {
    context
      .parse_create_type_post_body::<Self>(&Self::parser_config().create_type_post_body_properties);
  }

  /// Parse an `ALTER ...` DDL statement, e.g `ALTER TABLE t ADD COLUMN c INT`
  #[inline]
  fn parse_alter(context: &mut ParserContext<'_>) {
    context.parse_alter::<Self>(&Self::parser_config().alter_objects);
  }

  /// Parse postfix modifiers after `ALTER TABLE`, e.g `IF EXISTS`, `ONLY`
  #[inline]
  fn parse_alter_table_postfix_modifier(context: &mut ParserContext<'_>) {
    context.parse_alter_table_postfix_modifier::<Self>(
      &Self::parser_config().alter_table_postfix_modifiers,
    );
  }

  /// Parse ALTER TABLE actions using dispatch table
  #[inline]
  fn parse_alter_table_actions(context: &mut ParserContext<'_>) {
    context.parse_alter_table_actions::<Self>(&Self::parser_config().alter_table_actions);
  }

  /// Parse postfix modifiers after non-TABLE `ALTER <object>`, e.g `IF EXISTS`
  #[inline]
  fn parse_alter_object_postfix_modifier(context: &mut ParserContext<'_>) {
    context.parse_alter_object_postfix_modifier::<Self>(
      &Self::parser_config().alter_object_postfix_modifiers,
    );
  }

  /// Parse actions for non-TABLE `ALTER <object>` statements
  #[inline]
  fn parse_alter_object_actions(context: &mut ParserContext<'_>) {
    context.parse_alter_object_actions::<Self>(&Self::parser_config().alter_object_actions);
  }

  /// Parse ALTER COLUMN actions, e.g `SET DEFAULT expr`, `DROP DEFAULT`, `TYPE type`
  #[inline]
  fn parse_alter_column_action(context: &mut ParserContext<'_>) {
    context.parse_alter_column_action::<Self>(&Self::parser_config().alter_column_actions);
  }

  /// Parse a `DROP ...` DDL statement, e.g `DROP TABLE IF EXISTS t`
  #[inline]
  fn parse_drop(context: &mut ParserContext<'_>) {
    context.parse_drop::<Self>(&Self::parser_config().drop_objects);
  }

  /// Parse postfix modifiers after the DROP object keyword, e.g `IF EXISTS`
  #[inline]
  fn parse_drop_postfix_modifier(context: &mut ParserContext<'_>) {
    context.parse_drop_postfix_modifier::<Self>(&Self::parser_config().drop_postfix_modifiers);
  }

  /// Parse post-name properties for DROP, e.g `ON table`, `CASCADE`, `RESTRICT`
  #[inline]
  fn parse_drop_post_name(context: &mut ParserContext<'_>) {
    context.parse_drop_post_name::<Self>(&Self::parser_config().drop_post_name_properties);
  }

  /// Parse a `TRUNCATE ...` statement, e.g `TRUNCATE TABLE t`
  #[inline]
  fn parse_truncate(context: &mut ParserContext<'_>) {
    context.parse_truncate::<Self>();
  }

  /// Parse postfix modifiers after `TRUNCATE [TABLE]`, e.g `IF EXISTS`, `ONLY`
  #[inline]
  fn parse_truncate_postfix_modifier(context: &mut ParserContext<'_>) {
    context
      .parse_truncate_postfix_modifier::<Self>(&Self::parser_config().truncate_postfix_modifiers);
  }

  /// Parse post-name properties for TRUNCATE, e.g `CASCADE`, `RESTRICT`
  #[inline]
  fn parse_truncate_post_name(context: &mut ParserContext<'_>) {
    context.parse_truncate_post_name::<Self>(&Self::parser_config().truncate_post_name_properties);
  }

  /// Parse an `INSERT ...` DML statement, e.g `INSERT INTO t (a, b) VALUES (1, 2)`
  #[inline]
  fn parse_insert(context: &mut ParserContext<'_>) {
    context.parse_insert::<Self>(&InsertConfig::from_dialect::<Self>());
  }

  /// Parse an `UPDATE ...` DML statement, e.g `UPDATE t SET a = 1 WHERE b = 2`
  #[inline]
  fn parse_update(context: &mut ParserContext<'_>) {
    context.parse_update::<Self>(&UpdateConfig::from_dialect::<Self>());
  }

  /// Parse a `DELETE ...` DML statement, e.g `DELETE FROM t WHERE id = 1`
  #[inline]
  fn parse_delete(context: &mut ParserContext<'_>) {
    context.parse_delete::<Self>(&DeleteConfig::from_dialect::<Self>());
  }

  /// Parse a `MERGE ...` DML statement, e.g `MERGE INTO t USING s ON ...`
  #[inline]
  fn parse_merge(context: &mut ParserContext<'_>) {
    context.parse_merge::<Self>(&MergeConfig::from_dialect::<Self>());
  }

  /// Parse a `SET col = expr, ...` clause
  #[inline]
  fn parse_set_clause(context: &mut ParserContext<'_>) {
    context.parse_set_clause::<Self>();
  }

  /// Parse a `VALUES (...), (...)` or `DEFAULT VALUES` clause
  #[inline]
  fn parse_values_clause(context: &mut ParserContext<'_>) {
    context.parse_values_clause::<Self>();
  }

  /// Parse a `RETURNING expr [AS alias], ...` clause
  #[inline]
  fn parse_returning_clause(context: &mut ParserContext<'_>) {
    context.parse_returning_clause::<Self>(&Self::parser_config().returning_post_clauses);
  }

  /// Parse a `WITH ...` CTE-prefixed DML statement (`SELECT`, `INSERT`, `UPDATE`, `DELETE`, `MERGE`)
  #[inline]
  fn parse_with_statement(context: &mut ParserContext<'_>) {
    context.parse_with_statement::<Self>(&WithStatementConfig::from_dialect::<Self>());
  }

  /// Parse a `SELECT ...` query, e.g `SELECT a, b FROM t WHERE a > 0`
  #[inline]
  fn parse_select(context: &mut ParserContext<'_>) {
    context.parse_select::<Self>(&SelectConfig::from_dialect::<Self>());
  }

  /// Parse `TABLE table_name [ORDER BY ...] [LIMIT ...] [OFFSET ...] [FETCH ...]`
  #[inline]
  fn parse_table_statement(context: &mut ParserContext<'_>) {
    context.parse_table_statement::<Self>();
  }

  /// Parse CTE `SEARCH { BREADTH | DEPTH } FIRST BY col [, ...] SET seq_col` clause
  #[inline]
  fn parse_cte_search_clause(context: &mut ParserContext<'_>) {
    context.parse_cte_search_clause::<Self>();
  }

  /// Parse CTE `CYCLE col [, ...] SET mark_col [TO val DEFAULT val] USING path_col` clause
  #[inline]
  fn parse_cte_cycle_clause(context: &mut ParserContext<'_>) {
    context.parse_cte_cycle_clause::<Self>();
  }

  /// Parse `WITH [modifiers] name [(cols)] AS (SELECT ...) [, ...]`
  #[inline]
  fn parse_with_clause(context: &mut ParserContext<'_>) {
    context.parse_with_clause::<Self>(&WithClauseConfig::from_dialect::<Self>());
  }

  /// Parse `SELECT [DISTINCT|ALL] [TOP n] expr [AS alias], ...`
  #[inline]
  fn parse_select_clause(context: &mut ParserContext<'_>) {
    context.parse_select_clause::<Self>(&Self::parser_config().select_clause_modifiers);
  }

  /// Parse optional `FROM table [, table] ...`
  #[inline]
  fn parse_from_clause(context: &mut ParserContext<'_>) {
    context.parse_from_clause::<Self>();
  }

  /// Parse comma-separated table expressions with optional `JOIN`s
  #[inline]
  fn parse_from_tables(context: &mut ParserContext<'_>) {
    context.parse_from_tables::<Self>(&FromTablesConfig::from_dialect::<Self>());
  }

  /// Parse a single select item: `expr [EXCEPT|REPLACE] [AS alias]`
  #[inline]
  fn parse_select_item(context: &mut ParserContext<'_>) {
    context.parse_select_item::<Self>(&SelectItemConfig::from_dialect::<Self>());
  }

  /// Parse a `WHERE condition` clause
  #[inline]
  fn parse_where_clause(context: &mut ParserContext<'_>) {
    context.parse_where_clause::<Self>();
  }

  /// Parse a `GROUP BY expr, ...` clause
  #[inline]
  fn parse_group_by_clause(context: &mut ParserContext<'_>) {
    context.parse_group_by_clause::<Self>(&Self::parser_config().group_by_post_items);
  }

  /// Parse a `HAVING condition` clause
  #[inline]
  fn parse_having_clause(context: &mut ParserContext<'_>) {
    context.parse_having_clause::<Self>();
  }

  /// Parse an `ORDER BY expr [ASC|DESC], ...` clause
  #[inline]
  fn parse_order_by_clause(context: &mut ParserContext<'_>) {
    context.parse_order_by_clause::<Self>(&Self::parser_config().order_by_post_items);
  }

  /// Parse a `LIMIT count [, offset]` clause
  #[inline]
  fn parse_limit_clause(context: &mut ParserContext<'_>) {
    context.parse_limit_clause::<Self>(&Self::parser_config().limit_post_modifiers);
  }

  /// Parse an `OFFSET count` clause
  #[inline]
  fn parse_offset_clause(context: &mut ParserContext<'_>) {
    context.parse_offset_clause::<Self>();
  }

  /// Parse a `FETCH FIRST|NEXT count ROWS|ROW ONLY` clause
  #[inline]
  fn parse_fetch_clause(context: &mut ParserContext<'_>) {
    context.parse_fetch_clause::<Self>();
  }

  /// Parse a `WINDOW name AS (...)` clause
  #[inline]
  fn parse_window_clause(context: &mut ParserContext<'_>) {
    context.parse_window_clause::<Self>();
  }

  /// Parse a parenthesized window specification `([base_window] [PARTITION BY ...] [ORDER BY ...] [ROWS|RANGE ...])`
  #[inline]
  fn parse_window_specification(context: &mut ParserContext<'_>) {
    context.parse_window_specification::<Self>();
  }

  /// Parse a `QUALIFY condition` clause
  #[inline]
  fn parse_qualify_clause(context: &mut ParserContext<'_>) {
    context.parse_qualify_clause::<Self>();
  }

  /// Parse a DML query statement, e.g `SELECT ...`, `WITH ...`, `VALUES ...`, `FROM ...`, or `(SELECT ...)`
  #[inline]
  fn parse_dml_query_statement(context: &mut ParserContext<'_>) {
    context.parse_dml_query_statement::<Self>(&DmlQueryConfig::from_dialect::<Self>());
  }

  /// Parse an `EXPLAIN ...` statement, e.g `EXPLAIN ANALYZE SELECT 1`
  #[inline]
  fn parse_explain(context: &mut ParserContext<'_>) {
    context.parse_explain::<Self>();
  }

  /// Parse `EXPLAIN` options using dispatch table, e.g `ANALYZE`, `FORMAT JSON`
  #[inline]
  fn parse_explain_prefix_modifier(context: &mut ParserContext<'_>) {
    context.parse_explain_prefix_modifier::<Self>(&Self::parser_config().explain_prefix_modifiers);
  }

  /// Parse an expression or utility/command statement, e.g `SHOW TABLES` or `1 + 2`
  #[inline]
  fn parse_expression_or_command_statement(context: &mut ParserContext<'_>) {
    context.parse_expression_or_command_statement::<Self>();
  }

  /* Expression */

  /// Parse a single identifier (or allowed unquoted identifier keyword)
  #[inline]
  fn parse_identifier(context: &mut ParserContext<'_>) {
    context.parse_identifier::<Self>(&IdentifierConfig {
      allowed_unquoted: &Self::parser_config().allowed_unquoted_identifier_tokens,
    });
  }

  /// Parse a dotted table reference, e.g `db.schema.table`
  #[inline]
  fn parse_table_reference(context: &mut ParserContext<'_>) {
    context.parse_table_reference::<Self>(&IdentifierConfig {
      allowed_unquoted: &Self::parser_config().allowed_unquoted_identifier_tokens,
    });
  }

  /// Parse a table expression: `[LATERAL|UNNEST] table_ref|(subquery) [TABLESAMPLE|PIVOT|UNPIVOT] [AS alias [(cols)]]`
  #[inline]
  fn parse_table_expression(context: &mut ParserContext<'_>) {
    context.parse_table_expression::<Self>(&TableExpressionConfig::from_dialect::<
      Self,
    >());
  }

  /// Parse a dotted type reference, e.g `schema.my_type`
  #[inline]
  fn parse_type_reference(context: &mut ParserContext<'_>) {
    context.parse_type_reference::<Self>(&IdentifierConfig {
      allowed_unquoted: &Self::parser_config().allowed_unquoted_identifier_tokens,
    });
  }

  /// Parse a dotted function reference, e.g `schema.my_func`
  #[inline]
  fn parse_function_reference(context: &mut ParserContext<'_>) {
    context.parse_function_reference::<Self>(&IdentifierConfig {
      allowed_unquoted: &Self::parser_config().allowed_unquoted_identifier_tokens,
    });
  }

  /// Parse a schema reference, e.g `my_schema`
  #[inline]
  fn parse_schema_reference(context: &mut ParserContext<'_>) {
    context.parse_schema_reference::<Self>(&IdentifierConfig {
      allowed_unquoted: &Self::parser_config().allowed_unquoted_identifier_tokens,
    });
  }

  /// Parse a database reference, e.g `my_database`
  #[inline]
  fn parse_database_reference(context: &mut ParserContext<'_>) {
    context.parse_database_reference::<Self>(&IdentifierConfig {
      allowed_unquoted: &Self::parser_config().allowed_unquoted_identifier_tokens,
    });
  }

  /// Parse a SQL data type, e.g `INT`, `VARCHAR(255)`, `ARRAY<INT>`
  #[inline]
  fn parse_data_type(context: &mut ParserContext<'_>) {
    let config = Self::parser_config();
    context.parse_data_type::<Self>(&DataTypeConfig {
      data_type_keywords: &config.data_type_keywords,
      nested_type_keywords: &config.nested_type_keywords,
      allowed_unquoted: &config.allowed_unquoted_identifier_tokens,
      postfix_modifiers: &config.data_type_postfix_modifiers,
    });
  }

  /// Parse a SQL expression
  #[inline]
  fn parse_expression(context: &mut ParserContext<'_>) {
    context.parse_expression::<Self>(&ExpressionConfig::from_dialect::<Self>());
  }

  /// Parse an atom expression (literal, identifier, paren, star, placeholder)
  #[inline]
  fn parse_atom(context: &mut ParserContext<'_>) {
    context.parse_atom::<Self>(&ExpressionConfig::from_dialect::<Self>());
  }

  /// Parse a `GRANT ...` DCL statement, e.g `GRANT SELECT ON t TO user`
  #[inline]
  fn parse_grant(context: &mut ParserContext<'_>) {
    context.parse_grant::<Self>();
  }

  /// Parse prefix modifiers after `GRANT`
  #[inline]
  fn parse_grant_prefix_modifier(context: &mut ParserContext<'_>) {
    context.parse_grant_prefix_modifier::<Self>(&Self::parser_config().grant_prefix_modifiers);
  }

  /// Parse `ON` target for `GRANT`/`REVOKE` using dispatch table
  #[inline]
  fn parse_grant_target(context: &mut ParserContext<'_>) {
    context.parse_grant_target::<Self>(&Self::parser_config().grant_target_kinds);
  }

  /// Parse post-grantee properties for GRANT, e.g `WITH GRANT OPTION`
  #[inline]
  fn parse_grant_post_grantee(context: &mut ParserContext<'_>) {
    context.parse_grant_post_grantee::<Self>(&Self::parser_config().grant_post_grantee_properties);
  }

  /// Parse a `REVOKE ...` DCL statement, e.g `REVOKE SELECT ON t FROM user`
  #[inline]
  fn parse_revoke(context: &mut ParserContext<'_>) {
    context.parse_revoke::<Self>();
  }

  /// Parse prefix modifiers after `REVOKE`, e.g `GRANT OPTION FOR`
  #[inline]
  fn parse_revoke_prefix_modifier(context: &mut ParserContext<'_>) {
    context.parse_revoke_prefix_modifier::<Self>(&Self::parser_config().revoke_prefix_modifiers);
  }

  /// Parse post-grantee properties for REVOKE, e.g `CASCADE`, `RESTRICT`
  #[inline]
  fn parse_revoke_post_grantee(context: &mut ParserContext<'_>) {
    context
      .parse_revoke_post_grantee::<Self>(&Self::parser_config().revoke_post_grantee_properties);
  }

  /// Parse a `BEGIN ...` transaction statement, e.g `BEGIN TRANSACTION`
  #[inline]
  fn parse_begin(context: &mut ParserContext<'_>) {
    context.parse_begin::<Self>();
  }

  /// Parse post-keyword options for `BEGIN`, e.g `TRANSACTION`, `DEFERRED`, `IMMEDIATE`
  #[inline]
  fn parse_begin_post_keyword(context: &mut ParserContext<'_>) {
    context.parse_begin_post_keyword::<Self>(&Self::parser_config().begin_post_keyword);
  }

  /// Parse a `COMMIT ...` transaction statement, e.g `COMMIT`
  #[inline]
  fn parse_commit(context: &mut ParserContext<'_>) {
    context.parse_commit::<Self>();
  }

  /// Parse post-keyword options for `COMMIT`, e.g `AND CHAIN`, `RELEASE`
  #[inline]
  fn parse_commit_post_keyword(context: &mut ParserContext<'_>) {
    context.parse_commit_post_keyword::<Self>(&Self::parser_config().commit_post_keyword);
  }

  /// Parse a `ROLLBACK ...` transaction statement, e.g `ROLLBACK TO SAVEPOINT sp`
  #[inline]
  fn parse_rollback(context: &mut ParserContext<'_>) {
    context.parse_rollback::<Self>();
  }

  /// Parse post-keyword options for `ROLLBACK`, e.g `AND CHAIN`, `RELEASE`
  #[inline]
  fn parse_rollback_post_keyword(context: &mut ParserContext<'_>) {
    context.parse_rollback_post_keyword::<Self>(&Self::parser_config().rollback_post_keyword);
  }

  /* Command/utility statements */

  /// Parse a `SET [SESSION|LOCAL|GLOBAL] { special_form | variable = value [, ...] }` statement
  #[inline]
  fn parse_set_statement(context: &mut ParserContext<'_>) {
    context.parse_set_statement::<Self>(&SetConfig::from_dialect::<Self>());
  }

  /// Parse prefix modifiers after `SET`, e.g `SESSION`, `LOCAL`, `GLOBAL`
  #[inline]
  fn parse_set_prefix_modifier(context: &mut ParserContext<'_>) {
    context.parse_set_prefix_modifier::<Self>(&Self::parser_config().set_prefix_modifiers);
  }

  /// Parse a `USE [object_kind] target` statement
  #[inline]
  fn parse_use_statement(context: &mut ParserContext<'_>) {
    context.parse_use_statement::<Self>();
  }

  /// Parse prefix modifiers for `USE`, e.g `DATABASE`, `SCHEMA`, `WAREHOUSE`, `ROLE`
  #[inline]
  fn parse_use_prefix_modifier(context: &mut ParserContext<'_>) {
    context.parse_use_prefix_modifier::<Self>(&Self::parser_config().use_prefix_modifiers);
  }

  /// Parse a `DESCRIBE [options] table` or `DESC [options] table` statement
  #[inline]
  fn parse_describe_statement(context: &mut ParserContext<'_>) {
    context.parse_describe_statement::<Self>();
  }

  /// Parse prefix modifiers for `DESCRIBE`/`DESC`, e.g `EXTENDED`, `FORMATTED`, `TABLE`, `VIEW`
  #[inline]
  fn parse_describe_prefix_modifier(context: &mut ParserContext<'_>) {
    context
      .parse_describe_prefix_modifier::<Self>(&Self::parser_config().describe_prefix_modifiers);
  }

  /// Parse a `CALL procedure(args)` statement
  #[inline]
  fn parse_call_statement(context: &mut ParserContext<'_>) {
    context.parse_call_statement::<Self>();
  }

  /// Parse a `SAVEPOINT name` statement
  #[inline]
  fn parse_savepoint_statement(context: &mut ParserContext<'_>) {
    context.parse_savepoint_statement::<Self>();
  }

  /// Parse a `RELEASE [SAVEPOINT] name` statement
  #[inline]
  fn parse_release_savepoint_statement(context: &mut ParserContext<'_>) {
    context.parse_release_savepoint_statement::<Self>();
  }

  /// Parse a `LISTEN channel` statement
  #[inline]
  fn parse_listen_statement(context: &mut ParserContext<'_>) {
    context.parse_listen_statement::<Self>();
  }

  /// Parse a `NOTIFY channel [, 'payload']` statement
  #[inline]
  fn parse_notify_statement(context: &mut ParserContext<'_>) {
    context.parse_notify_statement::<Self>();
  }

  /// Parse a `COPY table FROM/TO file [options]` statement
  #[inline]
  fn parse_copy_statement(context: &mut ParserContext<'_>) {
    context.parse_copy_statement::<Self>();
  }

  /// Parse post-target clauses for COPY, e.g `WITH (FORMAT csv)`, `FILE_FORMAT = (...)`
  #[inline]
  fn parse_copy_post_target(context: &mut ParserContext<'_>) {
    context.parse_copy_post_target::<Self>(&Self::parser_config().copy_post_target_clauses);
  }

  /// Parse a `LOCK [TABLE] name [IN mode MODE] [NOWAIT]` statement
  #[inline]
  fn parse_lock_statement(context: &mut ParserContext<'_>) {
    context.parse_lock_statement::<Self>();
  }

  /// Parse post-name clauses for LOCK, e.g `IN ... MODE`, `NOWAIT`
  #[inline]
  fn parse_lock_post_name(context: &mut ParserContext<'_>) {
    context.parse_lock_post_name::<Self>(&Self::parser_config().lock_post_name_clauses);
  }

  /// Parse an `ANALYZE ...` statement, e.g `ANALYZE TABLE t`
  #[inline]
  fn parse_analyze_statement(context: &mut ParserContext<'_>) {
    context.parse_analyze_statement::<Self>(&AnalyzeConfig::from_dialect::<Self>());
  }

  /// Parse post-table properties for `ANALYZE`, e.g `COMPUTE STATISTICS`
  #[inline]
  fn parse_analyze_post_table(context: &mut ParserContext<'_>) {
    context.parse_analyze_post_table::<Self>(&Self::parser_config().analyze_post_table_properties);
  }

  /// Parse a `VACUUM ...` statement, e.g `VACUUM FULL t`
  #[inline]
  fn parse_vacuum_statement(context: &mut ParserContext<'_>) {
    context.parse_vacuum_statement::<Self>(&VacuumConfig::from_dialect::<Self>());
  }

  /// Parse post-table properties for `VACUUM`, e.g `INTO 'file'`
  #[inline]
  fn parse_vacuum_post_table(context: &mut ParserContext<'_>) {
    context.parse_vacuum_post_table::<Self>(&Self::parser_config().vacuum_post_table_properties);
  }

  /// Parse a `REFRESH ...` statement, e.g `REFRESH MATERIALIZED VIEW v`
  #[inline]
  fn parse_refresh_statement(context: &mut ParserContext<'_>) {
    context.parse_refresh_statement::<Self>();
  }

  /// Parse postfix modifiers for `REFRESH`, e.g `CONCURRENTLY`
  #[inline]
  fn parse_refresh_postfix_modifier(context: &mut ParserContext<'_>) {
    context
      .parse_refresh_postfix_modifier::<Self>(&Self::parser_config().refresh_postfix_modifiers);
  }

  /// Parse post-name properties for `REFRESH`, e.g `WITH DATA`, `WITH NO DATA`
  #[inline]
  fn parse_refresh_post_name(context: &mut ParserContext<'_>) {
    context.parse_refresh_post_name::<Self>(&Self::parser_config().refresh_post_name_properties);
  }

  /// Parse a `PRAGMA ...` statement, e.g `PRAGMA table_info('t')`
  #[inline]
  fn parse_pragma_statement(context: &mut ParserContext<'_>) {
    context.parse_pragma_statement::<Self>(&PragmaConfig::from_dialect::<Self>());
  }

  /// Parse an `ATTACH ...` statement, e.g `ATTACH DATABASE 'file.db' AS db`
  #[inline]
  fn parse_attach_statement(context: &mut ParserContext<'_>) {
    context.parse_attach_statement::<Self>();
  }

  /// Parse a `DETACH ...` statement, e.g `DETACH DATABASE db`
  #[inline]
  fn parse_detach_statement(context: &mut ParserContext<'_>) {
    context.parse_detach_statement::<Self>();
  }

  /// Parse a `KILL ...` statement, e.g `KILL QUERY 42`
  #[inline]
  fn parse_kill_statement(context: &mut ParserContext<'_>) {
    context.parse_kill_statement::<Self>(&KillConfig::from_dialect::<Self>());
  }

  /// Parse a `CACHE ...` statement, e.g `CACHE TABLE t AS SELECT 1`
  #[inline]
  fn parse_cache_statement(context: &mut ParserContext<'_>) {
    context.parse_cache_statement::<Self>();
  }

  /// Parse prefix modifiers for `CACHE`, e.g `LAZY`
  #[inline]
  fn parse_cache_prefix_modifier(context: &mut ParserContext<'_>) {
    context.parse_cache_prefix_modifier::<Self>(&Self::parser_config().cache_prefix_modifiers);
  }

  /// Parse post-name properties for `CACHE`, e.g `OPTIONS (...)`
  #[inline]
  fn parse_cache_post_name(context: &mut ParserContext<'_>) {
    context.parse_cache_post_name::<Self>(&Self::parser_config().cache_post_name_properties);
  }

  /// Parse an `UNCACHE ...` statement, e.g `UNCACHE TABLE t`
  #[inline]
  fn parse_uncache_statement(context: &mut ParserContext<'_>) {
    context.parse_uncache_statement::<Self>();
  }

  /// Parse a `LOAD ...` statement, e.g `LOAD DATA INFILE 'file' INTO TABLE t`
  #[inline]
  fn parse_load_statement(context: &mut ParserContext<'_>) {
    context.parse_load_statement::<Self>(&LoadConfig::from_dialect::<Self>());
  }

  /// Parse a `SHOW ...` statement, e.g `SHOW TABLES FROM db`
  #[inline]
  fn parse_show_statement(context: &mut ParserContext<'_>) {
    context.parse_show_statement::<Self>(&ShowConfig::from_dialect::<Self>());
  }

  /// Parse prefix modifiers after `SHOW`, e.g `FULL`, `TERSE`
  #[inline]
  fn parse_show_prefix_modifier(context: &mut ParserContext<'_>) {
    context.parse_show_prefix_modifier::<Self>(&Self::parser_config().show_prefix_modifiers);
  }

  /// Parse post-subject clauses for `SHOW`, e.g `FROM db`, `LIKE '%pattern%'`, `WHERE ...`
  #[inline]
  fn parse_show_post_subject(context: &mut ParserContext<'_>) {
    context.parse_show_post_subject::<Self>(&Self::parser_config().show_post_subject);
  }

  /// Parse an `EXECUTE ...` statement, e.g `EXECUTE stmt_name(1, 2)`
  #[inline]
  fn parse_execute_statement(context: &mut ParserContext<'_>) {
    context.parse_execute_statement::<Self>();
  }

  /// Parse a `FETCH ...` cursor statement, e.g `FETCH NEXT FROM cursor_name`
  #[inline]
  fn parse_fetch_statement(context: &mut ParserContext<'_>) {
    context.parse_fetch_statement::<Self>();
  }

  /// Parse `COMMENT ON <object> target IS expr` statement
  #[inline]
  fn parse_comment_statement(context: &mut ParserContext<'_>) {
    context.parse_comment_statement::<Self>(&CommentConfig::from_dialect::<Self>());
  }

  /// Parse `DECLARE name [AS] data_type [DEFAULT expr | = expr]` or `DECLARE name CURSOR [FOR query]`
  #[inline]
  fn parse_declare_statement(context: &mut ParserContext<'_>) {
    context.parse_declare_statement::<Self>();
  }

  /* Tokenizer methods - override to customize dialect behavior */

  /// Tokenize the next SQL token
  #[inline]
  fn tokenize_next(context: &mut ParserContext<'_>) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_next(Self::tokenizer_config())
  }

  /// Tokenize the next JSONPath token
  #[inline]
  fn tokenize_json_path_next(context: &mut ParserContext<'_>) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_json_path_next(&JsonPathTokenizeConfig::from_dialect(
      Self::tokenizer_config(),
    ))
  }

  /// Tokenize a heredoc / dollar-quoted string
  #[inline]
  fn tokenize_heredoc_string(
    context: &mut ParserContext<'_>,
    config: &TokenizeHeredocStringConfig<'_>,
  ) -> Option<(OreqlSyntaxKind, OreqlString)> {
    context.tokenize_heredoc_string(config)
  }

  /// Tokenize a string literal
  #[inline]
  fn tokenize_string_lit(
    context: &mut ParserContext<'_>,
    config: &TokenizeStringConfig<'_>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_string_lit(config)
  }

  /// Tokenize a quoted identifier
  #[inline]
  fn tokenize_quoted_identifier(
    context: &mut ParserContext<'_>,
    config: &TokenizeQuotedIdentifierConfig<'_>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_quoted_identifier(config)
  }

  /// Tokenize a number literal
  #[inline]
  fn tokenize_number_lit(context: &mut ParserContext<'_>) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_number_lit()
  }

  /// Tokenize a prefixed string (b'...', x'...', N'...', etc)
  #[inline]
  fn tokenize_prefixed_string(
    context: &mut ParserContext<'_>,
    config: &TokenizePrefixedStringConfig<'_>,
  ) -> Option<(OreqlSyntaxKind, OreqlString)> {
    context.tokenize_prefixed_string(config)
  }

  /// Tokenize an identifier or keyword
  #[inline]
  fn tokenize_identifier_or_keyword(
    context: &mut ParserContext<'_>,
    config: &TokenizeIdentifierConfig<'_>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_identifier_or_keyword(config)
  }

  /// Tokenize an inline comment
  #[inline]
  fn tokenize_inline_comment(
    context: &mut ParserContext<'_>,
    config: &TokenizeInlineCommentConfig<'_>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_inline_comment(config)
  }

  /// Tokenize an operator
  #[inline]
  fn tokenize_operator(
    context: &mut ParserContext<'_>,
    config: &TokenizeOperatorConfig<'_>,
  ) -> Option<(OreqlSyntaxKind, OreqlString)> {
    context.tokenize_operator(config)
  }

  /// Tokenize a variable
  #[inline]
  fn tokenize_variable(
    context: &mut ParserContext<'_>,
    config: &TokenizeVariableConfig<'_>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_variable(config)
  }

  /// Tokenize whitespace (spaces and tabs)
  #[inline]
  fn tokenize_whitespace(context: &mut ParserContext<'_>) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_whitespace()
  }

  /// Tokenize a newline
  #[inline]
  fn tokenize_newline(context: &mut ParserContext<'_>) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_newline()
  }

  /// Tokenize a block comment
  #[inline]
  fn tokenize_block_comment(
    context: &mut ParserContext<'_>,
    config: &TokenizeBlockCommentConfig<'_>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_block_comment(config)
  }
}
