mod context;
pub mod parser_config;
pub mod tokenizer_config;

use crate::types::SyntaxDispatchTable;
use crate::{
  OreqlDiagnosticKind, OreqlString, OreqlStringPool, OreqlSyntaxKind, OreqlSyntaxNodeId,
  OreqlSyntaxTree,
};

pub use context::ParserContext;
pub use context::tokenize::{
  PeekResult, SkipTriviaConfig, TokenizeConfig, TokenizeIdentifierConfig,
  TokenizeInlineCommentConfig, TokenizeOperatorConfig, TokenizePrefixedStringConfig,
  TokenizeQuotedIdentifierConfig, TokenizeStringConfig, TokenizeVariableConfig,
};
pub use context::{
  ColumnConstraintsConfig, ColumnDefinitionConflictGroupsConfig, ColumnGeneratedConstraintConfig,
  CreateConfig, CreateTableConfig, CreateTableConflictGroupsConfig, CreateTablePostAliasConfig,
  CreateTablePostBodyConfig, CreateTablePostNameConfig, CreateTablePostSchemaConfig,
  CreateTablePostfixModifierConfig, CreateTablePrefixModifierConfig, CreateTableSchemaConfig,
  JsonPathTokenizeConfig, TableConstraintsConfig,
};
pub use parser_config::DialectParserConfig;
pub use tokenizer_config::DialectTokenizerConfig;

/// Default base dialect with unmodified parser and tokenizer configs
pub struct BaseDialect;
impl DialectParser for BaseDialect {}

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
  #[inline]
  fn parse_with_dispatch_table<G: Copy + Into<u8>>(
    context: &mut ParserContext<'_>,
    table: &SyntaxDispatchTable<G>,
  ) {
    context.parse_with_dispatch_table::<Self, G>(table);
  }

  /// Parse a single SQL statement, e.g `SELECT ...`, `CREATE TABLE ...`, `INSERT INTO ...`
  #[inline]
  fn parse_statement(context: &mut ParserContext<'_>) {
    context.parse_statement::<Self>(Self::parser_config());
  }

  /// Parse a `CREATE ...` DDL statement, e.g `CREATE TABLE t (...)`, `CREATE VIEW v AS ...`
  #[inline]
  fn parse_create(context: &mut ParserContext<'_>) {
    context.parse_create::<Self>(&CreateConfig {
      creatable_objects: &Self::parser_config().creatable_objects,
    });
  }

  /// Parse `CREATE [1] TABLE [2] name [3] { schema | [AS] query | LIKE | CLONE } [4]`
  #[inline]
  fn parse_create_table(context: &mut ParserContext<'_>) {
    let config = Self::parser_config();
    context.parse_create_table::<Self>(&CreateTableConfig {
      ctas_support: config.ctas_support,
      copy_clauses: &config.create_table_copy_clauses,
    });
  }

  /// Check for conflicting modifier/property groups in a `CREATE TABLE` statement
  #[inline]
  fn parse_create_table_check_conflict_groups(
    context: &mut ParserContext<'_>,
    node: OreqlSyntaxNodeId,
  ) {
    context.parse_create_table_check_conflict_groups(
      &CreateTableConflictGroupsConfig {
        conflict_groups: &Self::parser_config().create_table_statement_conflict_groups,
      },
      node,
    );
  }

  /// Parse prefix modifiers before `TABLE`, e.g `OR REPLACE GLOBAL TEMPORARY`
  #[inline]
  fn parse_create_table_prefix_modifier(context: &mut ParserContext<'_>) {
    let config = Self::parser_config();
    context.parse_create_table_prefix_modifier::<Self>(&CreateTablePrefixModifierConfig {
      modifiers: &config.create_table_prefix_modifiers,
    });
  }

  /// Parse postfix modifiers after `TABLE`, e.g `IF NOT EXISTS`
  #[inline]
  fn parse_create_table_postfix_modifier(context: &mut ParserContext<'_>) {
    let config = Self::parser_config();
    context.parse_create_table_postfix_modifier::<Self>(&CreateTablePostfixModifierConfig {
      modifiers: &config.create_table_postfix_modifiers,
    });
  }

  /// Schema path: `(columns) [post_schema] [[AS] query]`
  #[inline]
  fn parse_create_table_schema(context: &mut ParserContext<'_>) {
    let config = Self::parser_config();
    context.parse_create_table_schema::<Self>(&CreateTableSchemaConfig {
      ctas_support: config.ctas_support,
      copy_clauses: &config.create_table_copy_clauses,
      table_constraints: &config.table_constraints,
    });
  }

  /// Parse a single column definition inside `CREATE TABLE (...)`, e.g `id INT NOT NULL PRIMARY KEY`
  #[inline]
  fn parse_column_definition(context: &mut ParserContext<'_>) {
    context.parse_column_definition::<Self>();
  }

  /// Parse all column-level constraints using the dialect's column constraint dispatch table
  #[inline]
  fn parse_column_constraints(context: &mut ParserContext<'_>) {
    context.parse_column_constraints::<Self>(&ColumnConstraintsConfig {
      constraints: &Self::parser_config().column_constraints,
    });
  }

  /// Check for conflicting constraint groups on a `ColumnDefinition`
  #[inline]
  fn parse_column_definition_check_conflict_groups(
    context: &mut ParserContext<'_>,
    node: OreqlSyntaxNodeId,
  ) {
    context.parse_column_definition_check_conflict_groups(
      &ColumnDefinitionConflictGroupsConfig {
        conflict_groups: &Self::parser_config().column_definition_conflict_groups,
      },
      node,
    );
  }

  /// Parse `NOT NULL` column constraint
  #[inline]
  fn parse_column_not_null_constraint(context: &mut ParserContext<'_>) {
    context.parse_column_not_null_constraint::<Self>();
  }

  /// Parse `NULL` column constraint
  #[inline]
  fn parse_column_null_constraint(context: &mut ParserContext<'_>) {
    context.parse_column_null_constraint::<Self>();
  }

  /// Parse inline `PRIMARY KEY` column constraint
  #[inline]
  fn parse_column_primary_key_constraint(context: &mut ParserContext<'_>) {
    context.parse_column_primary_key_constraint::<Self>();
  }

  /// Parse inline `UNIQUE` column constraint
  #[inline]
  fn parse_column_unique_constraint(context: &mut ParserContext<'_>) {
    context.parse_column_unique_constraint::<Self>();
  }

  /// Parse `DEFAULT <expr>` column constraint
  #[inline]
  fn parse_column_default_constraint(context: &mut ParserContext<'_>) {
    context.parse_column_default_constraint::<Self>();
  }

  /// Parse `CHECK (<expr>)` column constraint
  #[inline]
  fn parse_column_check_constraint(context: &mut ParserContext<'_>) {
    context.parse_column_check_constraint::<Self>();
  }

  /// Parse `REFERENCES ...` column constraint
  #[inline]
  fn parse_column_references_constraint(context: &mut ParserContext<'_>) {
    context.parse_column_references_constraint::<Self>();
  }

  /// Parse `AUTO_INCREMENT` / `AUTOINCREMENT` column constraint
  #[inline]
  fn parse_column_auto_increment_constraint(context: &mut ParserContext<'_>) {
    context.parse_column_auto_increment_constraint::<Self>();
  }

  /// Parse `GENERATED [ALWAYS | BY DEFAULT] AS IDENTITY [(...)]` or `IDENTITY [(...)]`
  #[inline]
  fn parse_column_identity_constraint(context: &mut ParserContext<'_>) {
    context.parse_column_identity_constraint::<Self>();
  }

  /// Parse `GENERATED [ALWAYS | BY DEFAULT] AS (<expr>) [STORED | VIRTUAL]`
  #[inline]
  fn parse_column_generated_constraint(context: &mut ParserContext<'_>) {
    context.parse_column_generated_constraint::<Self>(&ColumnGeneratedConstraintConfig {
      storage_keywords: Self::parser_config().generated_column_storage_keywords,
    });
  }

  /// Parse `COLLATE <collation>` column constraint
  #[inline]
  fn parse_column_collate_constraint(context: &mut ParserContext<'_>) {
    context.parse_column_collate_constraint::<Self>();
  }

  /// Parse `COMMENT '<text>'` column constraint
  #[inline]
  fn parse_column_comment_constraint(context: &mut ParserContext<'_>) {
    context.parse_column_comment_constraint::<Self>();
  }

  /// Parse `CHARACTER SET <charset>` column constraint
  #[inline]
  fn parse_column_character_set_constraint(context: &mut ParserContext<'_>) {
    context.parse_column_character_set_constraint::<Self>();
  }

  /// Parse `ON UPDATE <expr>` column constraint
  #[inline]
  fn parse_column_on_update_constraint(context: &mut ParserContext<'_>) {
    context.parse_column_on_update_constraint::<Self>();
  }

  /// Parse `CONSTRAINT <name> <constraint>` column constraint
  #[inline]
  fn parse_column_named_constraint(context: &mut ParserContext<'_>) {
    context.parse_column_named_constraint::<Self>(&ColumnConstraintsConfig {
      constraints: &Self::parser_config().column_constraints,
    });
  }

  /// Parse table-level `CONSTRAINT <name> <constraint>`
  #[inline]
  fn parse_table_named_constraint(context: &mut ParserContext<'_>) {
    context.parse_table_named_constraint::<Self>(&TableConstraintsConfig {
      constraints: &Self::parser_config().table_constraints,
    });
  }

  /// Parse table-level `PRIMARY KEY (<cols>)`
  #[inline]
  fn parse_table_primary_key_constraint(context: &mut ParserContext<'_>) {
    context.parse_table_primary_key_constraint::<Self>();
  }

  /// Parse table-level `UNIQUE [KEY|INDEX] [name] (<cols>)`
  #[inline]
  fn parse_table_unique_constraint(context: &mut ParserContext<'_>) {
    context.parse_table_unique_constraint::<Self>();
  }

  /// Parse table-level `FOREIGN KEY [name] (<cols>) REFERENCES ...`
  #[inline]
  fn parse_table_foreign_key_constraint(context: &mut ParserContext<'_>) {
    context.parse_table_foreign_key_constraint::<Self>();
  }

  /// Parse table-level `CHECK (<expr>)`
  #[inline]
  fn parse_table_check_constraint(context: &mut ParserContext<'_>) {
    context.parse_table_check_constraint::<Self>();
  }

  /// Parse inline `INDEX | KEY [name] (<cols>)` inside `CREATE TABLE (...)`
  #[inline]
  fn parse_table_index_definition(context: &mut ParserContext<'_>) {
    context.parse_table_index_definition::<Self>();
  }

  /// CTAS path: `[AS] [post_alias] { query | table_name }`
  #[inline]
  fn parse_create_table_as(context: &mut ParserContext<'_>) {
    context.parse_create_table_as::<Self>();
  }

  /// Post-name properties (shared, before dispatch)
  #[inline]
  fn parse_create_table_post_name(context: &mut ParserContext<'_>) {
    let config = Self::parser_config();
    context.parse_create_table_post_name::<Self>(&CreateTablePostNameConfig {
      properties: &config.create_table_post_name_properties,
    });
  }

  /// Post-schema properties, e.g `WITH(...)`, `ENGINE=InnoDB`, `INDEX(...)`
  #[inline]
  fn parse_create_table_post_schema(context: &mut ParserContext<'_>) {
    let config = Self::parser_config();
    context.parse_create_table_post_schema::<Self>(&CreateTablePostSchemaConfig {
      properties: &config.create_table_post_schema_properties,
    });
  }

  /// Post-alias properties (between `AS` and the query)
  #[inline]
  fn parse_create_table_post_alias(context: &mut ParserContext<'_>) {
    let config = Self::parser_config();
    context.parse_create_table_post_alias::<Self>(&CreateTablePostAliasConfig {
      properties: &config.create_table_post_alias_properties,
    });
  }

  /// Post-body properties (shared, after dispatch), e.g `PARTITION BY`, `CLUSTER BY`
  #[inline]
  fn parse_create_table_post_body(context: &mut ParserContext<'_>) {
    let config = Self::parser_config();
    context.parse_create_table_post_body::<Self>(&CreateTablePostBodyConfig {
      properties: &config.create_table_post_body_properties,
    });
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
    context.parse_insert();
  }

  /// Parse an `UPDATE ...` DML statement, e.g `UPDATE t SET a = 1 WHERE b = 2`
  #[inline]
  fn parse_update(context: &mut ParserContext<'_>) {
    context.parse_update();
  }

  /// Parse a `DELETE ...` DML statement, e.g `DELETE FROM t WHERE id = 1`
  #[inline]
  fn parse_delete(context: &mut ParserContext<'_>) {
    context.parse_delete();
  }

  /// Parse a `MERGE ...` DML statement, e.g `MERGE INTO t USING s ON ...`
  #[inline]
  fn parse_merge(context: &mut ParserContext<'_>) {
    context.parse_merge();
  }

  /// Parse a `SELECT ...` query, e.g `SELECT a, b FROM t WHERE a > 0`
  #[inline]
  fn parse_select(context: &mut ParserContext<'_>) {
    context.parse_select();
  }

  /// Parse a DML query statement, e.g `SELECT ...`, `WITH ...`, `VALUES ...`, `FROM ...`, or `(SELECT ...)`
  #[inline]
  fn parse_dml_query_statement(context: &mut ParserContext<'_>) {
    context.parse_dml_query_statement::<Self>();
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
    context.parse_identifier::<Self>(Self::parser_config());
  }

  /// Parse a dotted table reference, e.g `db.schema.table`
  #[inline]
  fn parse_table_reference(context: &mut ParserContext<'_>) {
    context.parse_table_reference::<Self>(Self::parser_config());
  }

  /// Parse a SQL data type, e.g `INT`, `VARCHAR(255)`, `ARRAY<INT>`
  #[inline]
  fn parse_data_type(context: &mut ParserContext<'_>) {
    context.parse_data_type::<Self>(Self::parser_config());
  }

  /// Parse a SQL expression
  #[inline]
  fn parse_expression(context: &mut ParserContext<'_>) {
    context.parse_expression::<Self>();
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

  /// Peek at the next token without consuming it
  #[inline]
  fn peek_next_token<'a>(context: &'a mut ParserContext<'_>) -> &'a PeekResult {
    let config = Self::tokenizer_config();
    context.peek_next_token::<Self>(&TokenizeConfig::from_dialect(config))
  }

  /// Peek at the `n`-th token ahead without consuming it
  #[inline]
  fn peek_nth_token<'a>(context: &'a mut ParserContext<'_>, n: usize) -> &'a PeekResult {
    let config = Self::tokenizer_config();
    context.peek_nth_token::<Self>(n, &TokenizeConfig::from_dialect(config))
  }

  /// Peek at the next non-trivia token without consuming it
  #[inline]
  fn peek_next_significant_token<'a>(context: &'a mut ParserContext<'_>) -> &'a PeekResult {
    let config = Self::tokenizer_config();
    context.peek_next_significant_token::<Self>(&TokenizeConfig::from_dialect(config))
  }

  /// Peek ahead to check whether the upcoming significant tokens match `sequence` in order
  #[inline]
  fn peek_significant_sequence(
    context: &mut ParserContext<'_>,
    sequence: &[OreqlSyntaxKind],
  ) -> bool {
    let config = Self::tokenizer_config();
    context.peek_significant_sequence::<Self>(sequence, &TokenizeConfig::from_dialect(config))
  }

  /// Consume a sequence of significant tokens matching `sequence` in order, otherwise optionally emit `diagnostic`
  #[inline]
  fn eat_significant_sequence(
    context: &mut ParserContext<'_>,
    sequence: &[OreqlSyntaxKind],
    diagnostic: Option<OreqlDiagnosticKind>,
  ) -> bool {
    let config = Self::tokenizer_config();
    context.eat_significant_sequence::<Self>(
      sequence,
      &TokenizeConfig::from_dialect(config),
      diagnostic,
    )
  }

  /// Consume and return the next token (including trivia)
  #[inline]
  fn eat_next_token(context: &mut ParserContext<'_>) -> (OreqlSyntaxKind, OreqlString) {
    let config = Self::tokenizer_config();
    context.eat_next_token::<Self>(&TokenizeConfig::from_dialect(config))
  }

  /// Consume any leading trivia, then consume and return the next significant token
  #[inline]
  fn eat_next_significant_token(context: &mut ParserContext<'_>) -> (OreqlSyntaxKind, OreqlString) {
    let config = Self::tokenizer_config();
    context.eat_next_significant_token::<Self>(&TokenizeConfig::from_dialect(config))
  }

  /// Consume consecutive whitespace tokens
  #[inline]
  fn consume_whitespace(context: &mut ParserContext<'_>) {
    let config = Self::tokenizer_config();
    context.consume_whitespace::<Self>(&TokenizeConfig::from_dialect(config))
  }

  /// Consume consecutive trivia tokens (whitespace, newlines, and comments)
  #[inline]
  fn consume_trivia(context: &mut ParserContext<'_>) {
    let config = Self::tokenizer_config();
    context.consume_trivia::<Self>(&TokenizeConfig::from_dialect(config))
  }

  /// Tokenize a run of horizontal whitespace, e.g spaces or tabs
  #[inline]
  fn tokenize_whitespace(context: &mut ParserContext<'_>) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_whitespace()
  }

  /// Tokenize a newline sequence, e.g `\n` or `\r\n`
  #[inline]
  fn tokenize_newline(context: &mut ParserContext<'_>) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_newline()
  }

  /// Tokenize a numeric literal, e.g `42`, `3.14`, or `1e-5`
  #[inline]
  fn tokenize_number_lit(context: &mut ParserContext<'_>) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_number_lit()
  }

  /// Tokenize an unquoted identifier or keyword, e.g `SELECT` or `my_col`
  #[inline]
  fn tokenize_identifier_or_keyword(
    context: &mut ParserContext<'_>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    let config = Self::tokenizer_config();
    context.tokenize_identifier_or_keyword(&TokenizeIdentifierConfig {
      keywords: &config.keywords,
      inline_comment_starts: config.inline_comment_starts,
      block_comment_delimiters: config.block_comment_delimiters,
    })
  }

  /// Tokenize a string literal, e.g `'hello'`
  #[inline]
  fn tokenize_string_lit(context: &mut ParserContext<'_>) -> (OreqlSyntaxKind, OreqlString) {
    let config = Self::tokenizer_config();
    context.tokenize_string_lit(&TokenizeStringConfig {
      quotes: config.string_quotes,
      escape_bytes: &config.string_escape_bytes,
    })
  }

  /// Tokenize a quoted identifier, e.g `"my_col"` or `` `my_col` ``
  #[inline]
  fn tokenize_quoted_identifier(context: &mut ParserContext<'_>) -> (OreqlSyntaxKind, OreqlString) {
    let config = Self::tokenizer_config();
    context.tokenize_quoted_identifier(&TokenizeQuotedIdentifierConfig {
      quotes: config.identifier_quotes,
      escape_bytes: &config.identifier_escape_bytes,
    })
  }

  /// Tokenize a single-line comment, e.g `-- comment`
  #[inline]
  fn tokenize_inline_comment(context: &mut ParserContext<'_>) -> (OreqlSyntaxKind, OreqlString) {
    let config = Self::tokenizer_config();
    context.tokenize_inline_comment(&TokenizeInlineCommentConfig {
      start_patterns: config.inline_comment_starts,
    })
  }

  /// Skip leading trivia (whitespace, newlines, and comments)
  #[inline]
  fn skip_trivia(context: &mut ParserContext<'_>) {
    let config = Self::tokenizer_config();
    context.skip_trivia(&SkipTriviaConfig {
      inline_comment_starts: config.inline_comment_starts,
      block_comment_delimiters: config.block_comment_delimiters,
    });
  }

  /// Tokenize a block comment between `open` and `close`, e.g `/* comment */`
  #[inline]
  fn tokenize_block_comment(
    context: &mut ParserContext<'_>,
    open: &[u8],
    close: &[u8],
  ) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_nested_block_comment(open, close)
  }

  /// Tokenize an operator or punctuation sequence, e.g `>=` or `||`
  #[inline]
  fn tokenize_operator(context: &mut ParserContext<'_>) -> Option<(OreqlSyntaxKind, OreqlString)> {
    context.tokenize_operator(&TokenizeOperatorConfig {
      operators: &Self::tokenizer_config().operators,
    })
  }

  /// Tokenize a prefixed string literal, e.g `X'1A'`, `B'01'`, or `N'abc'`
  #[inline]
  fn tokenize_prefixed_string(
    context: &mut ParserContext<'_>,
  ) -> Option<(OreqlSyntaxKind, OreqlString)> {
    let config = Self::tokenizer_config();
    context.tokenize_prefixed_string(&TokenizePrefixedStringConfig {
      bit_strings: config.bit_string_delimiters,
      hex_strings: config.hex_string_delimiters,
      byte_strings: config.byte_string_delimiters,
      raw_strings: config.raw_string_delimiters,
      national_strings: config.national_string_delimiters,
      unicode_strings: config.unicode_string_delimiters,
      heredoc_strings: config.heredoc_delimiters,
      string_escape_bytes: &config.string_escape_bytes,
      byte_string_escape_bytes: &config.byte_string_escape_bytes,
      are_escapes_allowed_in_raw_strings: &config.are_escapes_allowed_in_raw_strings,
    })
  }

  /// Tokenize a variable reference, e.g `@var` or `$1`
  #[inline]
  fn tokenize_variable(context: &mut ParserContext<'_>) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_variable(&TokenizeVariableConfig {
      allowed_bytes: &Self::tokenizer_config().variable_allowed_bytes,
    })
  }

  /* JSONPath tokenizer methods */

  #[inline]
  fn tokenize_json_path_whitespace(
    context: &mut ParserContext<'_>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_json_path_whitespace()
  }

  #[inline]
  fn tokenize_json_path_quoted(context: &mut ParserContext<'_>) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_json_path_quoted(&JsonPathTokenizeConfig::from_dialect(
      Self::tokenizer_config(),
    ))
  }

  #[inline]
  fn tokenize_json_path_operator(
    context: &mut ParserContext<'_>,
  ) -> Option<(OreqlSyntaxKind, OreqlString)> {
    context.tokenize_json_path_operator(&JsonPathTokenizeConfig::from_dialect(
      Self::tokenizer_config(),
    ))
  }

  #[inline]
  fn tokenize_json_path_number_lit(
    context: &mut ParserContext<'_>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_json_path_number_lit()
  }

  #[inline]
  fn tokenize_json_path_identifier(
    context: &mut ParserContext<'_>,
  ) -> (OreqlSyntaxKind, OreqlString) {
    context.tokenize_json_path_identifier(&JsonPathTokenizeConfig::from_dialect(
      Self::tokenizer_config(),
    ))
  }
}
