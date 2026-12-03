//! Maintenance and cache command parsers: `LOCK`, `ANALYZE`, `VACUUM`, `PRAGMA`, `REFRESH`, `CACHE`, `UNCACHE`, `KILL`

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `LOCK [TABLE] name [, ...] [IN mode MODE] [NOWAIT]`
  #[inline]
  pub fn parse_lock_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    // Consume `LOCK`, optional `TABLE`, and comma-separated target tables
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordLock));
    self.eat_next_significant_token::<D>();
    self.eat_if::<D>(OreqlSyntaxKind::KeywordTable);
    self.parse_comma_separated_table_references::<D>();
    // Parse post-name lock clauses via dispatch table
    D::parse_lock_post_name(self);
    self.builder.finish_node(OreqlSyntaxKind::LockStatement);
  }

  /// [Backbone] Parse post-name clauses for LOCK
  #[inline]
  pub fn parse_lock_post_name<D: DialectParser>(&mut self, clauses: &SyntaxDispatchTable) {
    self.parse_repeatable_dispatch::<D>(clauses);
  }

  /// [Dispatch handler] Parse `IN {ACCESS SHARE|ROW SHARE|...} MODE` lock mode clause
  #[inline]
  pub(crate) fn parse_lock_mode_clause<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordIn));
    self.eat_next_significant_token::<D>(); // IN
    loop {
      let (next, text_ref) = {
        let peek = self.peek_next_significant_token::<D>();
        (peek.kind, peek.string)
      };
      if matches!(
        next,
        OreqlSyntaxKind::Eof
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::CustomStatementDelimiter
          | OreqlSyntaxKind::KeywordNowait
      ) {
        break;
      }
      let is_mode = next == OreqlSyntaxKind::Identifier
        && text_ref.get(self.string_pool).eq_ignore_ascii_case(b"MODE");
      self.eat_next_significant_token::<D>();
      if is_mode {
        break;
      }
    }
  }

  /// [Backbone] Parse `ANALYZE [prefix_modifiers] [table [, ...]] [post_table]`
  #[inline]
  pub fn parse_analyze_statement<D: DialectParser>(&mut self, config: &AnalyzeConfig<'_>) {
    self.builder.start_node();
    // Consume `ANALYZE` and dispatch leading options
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAnalyze));
    self.eat_next_significant_token::<D>();
    self.parse_repeatable_dispatch::<D>(config.prefix_modifiers);
    // Parse optional target table list and post-table properties
    if !Self::is_at_command_end(self.next_significant_kind::<D>()) {
      self.parse_comma_separated_table_references::<D>();
    }
    D::parse_analyze_post_table(self);
    self.builder.finish_node(OreqlSyntaxKind::AnalyzeStatement);
  }

  /// [Backbone] Parse post-table properties for `ANALYZE`, e.g `COMPUTE STATISTICS`
  #[inline]
  pub fn parse_analyze_post_table<D: DialectParser>(&mut self, properties: &SyntaxDispatchTable) {
    self.parse_repeatable_dispatch::<D>(properties);
  }

  /// [Backbone] Parse `VACUUM [prefix_modifiers] [table [, ...]] [post_table]`
  #[inline]
  pub fn parse_vacuum_statement<D: DialectParser>(&mut self, config: &VacuumConfig<'_>) {
    self.builder.start_node();
    // Consume `VACUUM` and dispatch leading options
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordVacuum));
    self.eat_next_significant_token::<D>();
    self.parse_repeatable_dispatch::<D>(config.prefix_modifiers);
    // Parse optional target table list and post-table properties
    if !Self::is_at_command_end(self.next_significant_kind::<D>()) {
      self.parse_comma_separated_table_references::<D>();
    }
    D::parse_vacuum_post_table(self);
    self.builder.finish_node(OreqlSyntaxKind::VacuumStatement);
  }

  /// [Backbone] Parse post-table properties for `VACUUM`, e.g `INTO 'file'`, `RETAIN ...`
  #[inline]
  pub fn parse_vacuum_post_table<D: DialectParser>(&mut self, properties: &SyntaxDispatchTable) {
    self.parse_repeatable_dispatch::<D>(properties);
  }

  /// [Backbone] Parse `PRAGMA [prefix_modifiers] [name [= value | (value)]]`
  #[inline]
  pub fn parse_pragma_statement<D: DialectParser>(&mut self, config: &PragmaConfig<'_>) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordPragma));
    self.eat_next_significant_token::<D>(); // PRAGMA
    self.parse_repeatable_dispatch::<D>(config.prefix_modifiers);
    if !Self::is_at_command_end(self.next_significant_kind::<D>()) {
      D::parse_expression(self);
    }
    self.builder.finish_node(OreqlSyntaxKind::PragmaStatement);
  }

  /// [Backbone] Parse `REFRESH [MATERIALIZED] [VIEW|TABLE] [1] name [2]`
  ///
  /// - [1] postfix modifiers, e.g `CONCURRENTLY`
  /// - [2] post-name properties, e.g `WITH DATA`, `WITH NO DATA`
  #[inline]
  pub fn parse_refresh_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    // Consume `REFRESH`, optional `MATERIALIZED`, and optional `VIEW|TABLE`
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordRefresh));
    self.eat_next_significant_token::<D>();
    self.eat_if::<D>(OreqlSyntaxKind::KeywordMaterialized);
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordView | OreqlSyntaxKind::KeywordTable
    ) {
      self.eat_next_significant_token::<D>();
    }
    // Parse postfix modifiers, target name, and post-name properties
    D::parse_refresh_postfix_modifier(self);
    D::parse_table_reference(self);
    D::parse_refresh_post_name(self);
    self.builder.finish_node(OreqlSyntaxKind::RefreshStatement);
  }

  /// [Backbone] Parse postfix modifiers for `REFRESH`, e.g `CONCURRENTLY`
  #[inline]
  pub fn parse_refresh_postfix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_repeatable_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse post-name properties for `REFRESH`, e.g `WITH DATA`, `WITH NO DATA`
  #[inline]
  pub fn parse_refresh_post_name<D: DialectParser>(&mut self, properties: &SyntaxDispatchTable) {
    self.parse_repeatable_dispatch::<D>(properties);
  }

  /// [Backbone] Parse `CACHE [1] [TABLE] name [2] [AS query]`
  ///
  /// - [1] prefix modifiers, e.g `LAZY`
  /// - [2] post-name properties, e.g `OPTIONS (...)`
  #[inline]
  pub fn parse_cache_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    // Consume `CACHE`, prefix modifiers, and optional `TABLE`
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCache));
    self.eat_next_significant_token::<D>();
    D::parse_cache_prefix_modifier(self);
    self.eat_if::<D>(OreqlSyntaxKind::KeywordTable);
    // Parse target table, post-name properties, and optional `AS query`
    D::parse_table_reference(self);
    D::parse_cache_post_name(self);
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordAs) {
      D::parse_dml_query_statement(self);
    }
    self.builder.finish_node(OreqlSyntaxKind::CacheStatement);
  }

  /// [Backbone] Parse prefix modifiers for `CACHE`, e.g `LAZY`
  #[inline]
  pub fn parse_cache_prefix_modifier<D: DialectParser>(&mut self, modifiers: &SyntaxDispatchTable) {
    self.parse_repeatable_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse post-name properties for `CACHE`, e.g `OPTIONS (...)`
  #[inline]
  pub fn parse_cache_post_name<D: DialectParser>(&mut self, properties: &SyntaxDispatchTable) {
    self.parse_repeatable_dispatch::<D>(properties);
  }

  /// [Backbone] Parse `UNCACHE [TABLE] [IF EXISTS] name`
  #[inline]
  pub fn parse_uncache_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    // Consume `UNCACHE`, optional `TABLE`, and optional `IF EXISTS`
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordUncache));
    self.eat_next_significant_token::<D>();
    self.eat_if::<D>(OreqlSyntaxKind::KeywordTable);
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordIf) {
      self.expect::<D>(
        OreqlSyntaxKind::KeywordExists,
        OreqlDiagnosticKind::ExpectedToken { expected: "EXISTS" },
      );
    }
    // Parse target table reference
    D::parse_table_reference(self);
    self.builder.finish_node(OreqlSyntaxKind::UncacheStatement);
  }

  /// [Backbone] Parse `KILL [prefix_modifiers] [expr | WHERE condition]`
  #[inline]
  pub fn parse_kill_statement<D: DialectParser>(&mut self, config: &KillConfig<'_>) {
    self.builder.start_node();
    // Consume `KILL` and dispatch leading options
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordKill));
    self.eat_next_significant_token::<D>();
    self.parse_repeatable_dispatch::<D>(config.prefix_modifiers);
    // Parse `WHERE` filter or target expression
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWhere) {
      D::parse_where_clause(self);
    } else if !Self::is_at_command_end(self.next_significant_kind::<D>()) {
      D::parse_expression(self);
    }
    self.builder.finish_node(OreqlSyntaxKind::KillStatement);
  }
}

#[derive(Clone, Copy)]
pub struct AnalyzeConfig<'a> {
  pub prefix_modifiers: &'a SyntaxDispatchTable,
}

impl AnalyzeConfig<'static> {
  /// Construct an `AnalyzeConfig` from a dialect's parser config
  #[inline]
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      prefix_modifiers: &config.analyze_prefix_modifiers,
    }
  }
}

#[derive(Clone, Copy)]
pub struct VacuumConfig<'a> {
  pub prefix_modifiers: &'a SyntaxDispatchTable,
}

impl VacuumConfig<'static> {
  /// Construct a `VacuumConfig` from a dialect's parser config
  #[inline]
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      prefix_modifiers: &config.vacuum_prefix_modifiers,
    }
  }
}

#[derive(Clone, Copy)]
pub struct PragmaConfig<'a> {
  pub prefix_modifiers: &'a SyntaxDispatchTable,
}

impl PragmaConfig<'static> {
  /// Construct a `PragmaConfig` from a dialect's parser config
  #[inline]
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      prefix_modifiers: &config.pragma_prefix_modifiers,
    }
  }
}

#[derive(Clone, Copy)]
pub struct KillConfig<'a> {
  pub prefix_modifiers: &'a SyntaxDispatchTable,
}

impl KillConfig<'static> {
  /// Construct a `KillConfig` from a dialect's parser config
  #[inline]
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      prefix_modifiers: &config.kill_prefix_modifiers,
    }
  }
}
