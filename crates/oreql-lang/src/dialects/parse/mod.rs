mod configs;
mod context;
pub mod parser_config;
pub mod tokenizer_config;

use crate::{OreqlString, OreqlStringPool, OreqlSyntaxKind, OreqlSyntaxTree};

pub use configs::*;
pub use context::JsonPathTokenizeConfig;
pub use context::ParserContext;
pub use context::tokenize::{
  PeekResult, SkipTriviaConfig, TokenizeIdentifierConfig, TokenizeInlineCommentConfig,
  TokenizeOperatorConfig, TokenizePrefixedStringConfig, TokenizeQuotedIdentifierConfig,
  TokenizeStringConfig, TokenizeVariableConfig,
};
pub use parser_config::DialectParserConfig;
pub use tokenizer_config::DialectTokenizerConfig;

/// Default base dialect with unmodified parser and tokenizer configs
pub struct BaseDialect;
impl DialectParser for BaseDialect {}

/// Dialect customization trait exposing backbone parsing hooks and tokenizers
///
/// Backbone hooks are overridable structural parse points; leaf handlers are wired through [`DialectParserConfig`]
pub trait DialectParser: Sized + 'static {
  /* Config */

  /// Return the dialect's tokenizer config instantiated for `Self`
  #[inline]
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    oreql_utils::singleton::<DialectTokenizerConfig<Self>>()
  }

  /// Return the dialect's parser config instantiated for `Self`
  #[inline]
  fn parser_config() -> &'static DialectParserConfig<Self> {
    oreql_utils::singleton::<DialectParserConfig<Self>>()
  }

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
    context.parse_create_view();
  }

  /// Parse a `CREATE INDEX ...` DDL statement, e.g `CREATE INDEX idx ON t (col)`
  #[inline]
  fn parse_create_index(context: &mut ParserContext<'_>) {
    context.parse_create_index();
  }

  /// Parse a `CREATE DATABASE ...` DDL statement, e.g `CREATE DATABASE db`
  #[inline]
  fn parse_create_database(context: &mut ParserContext<'_>) {
    context.parse_create_database();
  }

  /// Parse a `CREATE SCHEMA ...` DDL statement, e.g `CREATE SCHEMA s`
  #[inline]
  fn parse_create_schema(context: &mut ParserContext<'_>) {
    context.parse_create_schema();
  }

  /// Parse a `CREATE SEQUENCE ...` DDL statement, e.g `CREATE SEQUENCE seq START WITH 1`
  #[inline]
  fn parse_create_sequence(context: &mut ParserContext<'_>) {
    context.parse_create_sequence();
  }

  /// Parse a `CREATE FUNCTION ...` DDL statement, e.g `CREATE FUNCTION f() RETURNS INT`
  #[inline]
  fn parse_create_function(context: &mut ParserContext<'_>) {
    context.parse_create_function();
  }

  /// Parse a `CREATE PROCEDURE ...` DDL statement, e.g `CREATE PROCEDURE p() BEGIN ... END`
  #[inline]
  fn parse_create_procedure(context: &mut ParserContext<'_>) {
    context.parse_create_procedure();
  }

  /// Parse a `CREATE TRIGGER ...` DDL statement, e.g `CREATE TRIGGER trg AFTER INSERT ON t`
  #[inline]
  fn parse_create_trigger(context: &mut ParserContext<'_>) {
    context.parse_create_trigger();
  }

  /// Parse a `CREATE TYPE ...` DDL statement, e.g `CREATE TYPE mood AS ENUM ('sad', 'happy')`
  #[inline]
  fn parse_create_type(context: &mut ParserContext<'_>) {
    context.parse_create_type();
  }

  /// Parse an `ALTER ...` DDL statement, e.g `ALTER TABLE t ADD COLUMN c INT`
  #[inline]
  fn parse_alter(context: &mut ParserContext<'_>) {
    context.parse_alter();
  }

  /// Parse a `DROP ...` DDL statement, e.g `DROP TABLE IF EXISTS t`
  #[inline]
  fn parse_drop(context: &mut ParserContext<'_>) {
    context.parse_drop();
  }

  /// Parse a `TRUNCATE ...` statement, e.g `TRUNCATE TABLE t`
  #[inline]
  fn parse_truncate(context: &mut ParserContext<'_>) {
    context.parse_truncate();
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
    context.parse_returning_clause::<Self>();
  }

  /// Parse a `WITH ...` CTE-prefixed DML statement (`SELECT`, `INSERT`, `UPDATE`, `DELETE`, `MERGE`)
  #[inline]
  fn parse_with_statement(context: &mut ParserContext<'_>) {
    context.parse_with_statement::<Self>(&WithStatementConfig::from_dialect::<Self>());
  }

  /// Parse a `SELECT ...` query, e.g `SELECT a, b FROM t WHERE a > 0`
  #[inline]
  fn parse_select(context: &mut ParserContext<'_>) {
    context.parse_select::<Self>(&Self::parser_config().select_post_from_clauses);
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
    context.parse_group_by_clause::<Self>();
  }

  /// Parse a `HAVING condition` clause
  #[inline]
  fn parse_having_clause(context: &mut ParserContext<'_>) {
    context.parse_having_clause::<Self>();
  }

  /// Parse an `ORDER BY expr [ASC|DESC], ...` clause
  #[inline]
  fn parse_order_by_clause(context: &mut ParserContext<'_>) {
    context.parse_order_by_clause::<Self>();
  }

  /// Parse a `LIMIT count [, offset]` clause
  #[inline]
  fn parse_limit_clause(context: &mut ParserContext<'_>) {
    context.parse_limit_clause::<Self>();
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
    context.parse_dml_query_statement::<Self>(&Self::parser_config().set_operation_post_clauses);
  }

  /// Parse an expression or utility/command statement, e.g `SHOW TABLES` or `1 + 2`
  #[inline]
  fn parse_expression_or_command_statement(context: &mut ParserContext<'_>) {
    context.parse_expression_or_command_statement();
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
    context.parse_table_expression::<Self>(&TableExpressionConfig::from_dialect::<Self>());
  }

  /// Parse a dotted type reference, e.g `schema.my_type`
  #[inline]
  fn parse_type_reference(context: &mut ParserContext<'_>) {
    context.parse_type_reference::<Self>(&IdentifierConfig {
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
    context.parse_grant();
  }

  /// Parse a `REVOKE ...` DCL statement, e.g `REVOKE SELECT ON t FROM user`
  #[inline]
  fn parse_revoke(context: &mut ParserContext<'_>) {
    context.parse_revoke();
  }

  /// Parse a `BEGIN ...` transaction statement, e.g `BEGIN TRANSACTION`
  #[inline]
  fn parse_begin(context: &mut ParserContext<'_>) {
    context.parse_begin();
  }

  /// Parse a `COMMIT ...` transaction statement, e.g `COMMIT`
  #[inline]
  fn parse_commit(context: &mut ParserContext<'_>) {
    context.parse_commit();
  }

  /// Parse a `ROLLBACK ...` transaction statement, e.g `ROLLBACK TO SAVEPOINT sp`
  #[inline]
  fn parse_rollback(context: &mut ParserContext<'_>) {
    context.parse_rollback();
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
}
