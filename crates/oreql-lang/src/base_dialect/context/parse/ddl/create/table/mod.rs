//! Backbone parsing methods for `CREATE TABLE`
//!
//! Every public method here corresponds to an overrideable hook on [`DialectParser`](crate::base_dialect::DialectParser)
//! Non-backbone leaf handlers wired from [`DialectParserConfig`](crate::base_dialect::DialectParserConfig) dispatch tables live in [`handlers`]

mod handlers;
pub use handlers::{
  ColumnConstraintConfig, ColumnConstraintValue, ColumnGeneratedConstraintConfig,
  KeyConstraintConfig, PropertyEqMode, PropertyValueKind,
  TablePropertyConfig,
};

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::base_dialect::parser_config::CtasSupport;
use crate::types::{SyntaxDispatchEntry, SyntaxDispatchTable};
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

pub struct CreateTableConfig<'a> {
  pub ctas_support: CtasSupport,
  pub as_clauses: &'a SyntaxDispatchTable,
}

pub struct CreateTableSchemaConfig<'a> {
  pub ctas_support: CtasSupport,
  pub as_clauses: &'a SyntaxDispatchTable,
  pub table_constraints: &'a SyntaxDispatchTable,
}

impl ParserContext<'_> {
  /// [Backbone] Parse `CREATE [1] TABLE [2] name [3] { schema | [AS] query | LIKE | CLONE | COPY } [4]`
  ///
  /// - [1] prefix modifiers, e.g `OR REPLACE MULTISET GLOBAL TEMPORARY`
  /// - [2] postfix modifiers, e.g `IF NOT EXISTS`
  /// - [3] post-name properties (shared before dispatch, including `OF` and `PARTITION OF`)
  /// - [4] post-body properties (shared after dispatch)
  #[inline]
  pub fn parse_create_table<D: DialectParser>(&mut self, config: &CreateTableConfig) {
    self.builder.start_node();

    // CREATE (or dialect REPLACE)
    let (create_kind, _) = self.eat_next_significant_token::<D>();
    debug_assert!(
      matches!(
        create_kind,
        OreqlSyntaxKind::KeywordCreate | OreqlSyntaxKind::KeywordReplace
      ),
      "parse_create_table called on non-CREATE/REPLACE token"
    );

    // [1] prefix modifiers
    D::parse_create_table_prefix_modifier(self);

    // TABLE
    if !self.eat_if::<D>(OreqlSyntaxKind::KeywordTable) {
      self.synchronize_to_table_keyword::<D>();
      self.eat_if::<D>(OreqlSyntaxKind::KeywordTable);
    }

    // [2] postfix modifiers
    D::parse_create_table_postfix_modifier(self);

    // name
    D::parse_name_reference(self);

    // [3] post-name
    D::parse_create_table_post_name(self);

    // Recover any redundant tokens between post-name properties and table body
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen)
      && self
        .match_create_table_as_clause_from::<D>(config.as_clauses, 0)
        .is_none()
      && D::parser_config()
        .create_table_post_body_properties
        .match_prefix::<D>(self)
        .is_none()
    {
      let end_tokens = &D::parser_config().statement_end_tokens;
      let mut index = 0usize;
      let has_lparen = loop {
        let kind = self.peek_nth_significant_token::<D>(index).kind;
        if kind == OreqlSyntaxKind::LParen {
          break true;
        }
        if end_tokens.contains(kind) {
          break false;
        }
        index += 1;
      };
      if has_lparen {
        self.synchronize_until::<D>(
          OreqlDiagnosticKind::UnexpectedToken,
          |kind| {
            matches!(
              kind,
              OreqlSyntaxKind::LParen | OreqlSyntaxKind::KeywordAs | OreqlSyntaxKind::KeywordLike
            )
          },
        );
      }
    }

    // Dispatch to schema path or CTAS query
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen)
      && !(config.ctas_support.contains(CtasSupport::ALLOWED_AS_SCHEMA)
        && self
          .match_create_table_as_clause_from::<D>(config.as_clauses, 0)
          .is_some())
    {
      D::parse_create_table_schema(self);
      D::parse_create_table_post_schema(self);
      if config
        .ctas_support
        .contains(CtasSupport::ALLOWED_AFTER_SCHEMA)
        && self
          .match_create_table_as_clause_from::<D>(config.as_clauses, 0)
          .is_some()
      {
        D::parse_create_table_as(self);
      }
    } else if config.ctas_support.contains(CtasSupport::ALLOWED_AS_SCHEMA) {
      D::parse_create_table_as(self);
    }

    // [4] post-body
    D::parse_create_table_post_body(self);

    // Recover any trailing unrecognized tokens on this statement
    if !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::Semicolon | OreqlSyntaxKind::CustomStatementDelimiter | OreqlSyntaxKind::Eof
    ) {
      self.synchronize_create_table_tail::<D>();
    }

    self
      .builder
      .finish_node(OreqlSyntaxKind::CreateTableStatement);
  }


  /// Synchronize past unexpected prefix tokens until `TABLE` (or statement boundary)
  #[inline]
  fn synchronize_to_table_keyword<D: DialectParser>(&mut self) {
    self.synchronize_until::<D>(
      OreqlDiagnosticKind::ExpectedKeyword { expected: "TABLE" },
      |kind| kind == OreqlSyntaxKind::KeywordTable,
    );
  }


  /// Synchronize past trailing unexpected tokens after a `CREATE TABLE` body until statement boundary
  #[inline]
  fn synchronize_create_table_tail<D: DialectParser>(&mut self) {
    self.synchronize_until::<D>(
      OreqlDiagnosticKind::UnexpectedToken,
      |_| false,
    );
  }


  /// [Backbone] Parse the parenthesized schema path `(column_or_constraint, ...)`
  #[inline]
  pub fn parse_create_table_schema<D: DialectParser>(&mut self, config: &CreateTableSchemaConfig) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen));
    // Check if this schema is followed by a CTAS clause
    let is_cta = config
      .ctas_support
      .contains(CtasSupport::ALLOWED_AFTER_SCHEMA)
      && self.is_schema_followed_by_ctas::<D>(config.as_clauses);

    // Consume opening paren
    self.eat_next_significant_token::<D>();

    // Parse column definitions and table constraints
    while !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::RParen
        | OreqlSyntaxKind::Semicolon
        | OreqlSyntaxKind::CustomStatementDelimiter
        | OreqlSyntaxKind::Eof
    ) {
      if let Some((entry, matched_count)) = config.table_constraints.match_prefix::<D>(self) {
        if let Some(parse_fn) = entry.parse_fn {
          parse_fn(self);
        } else {
          for _ in 0..matched_count {
            self.eat_next_significant_token::<D>();
          }
        }
      } else if is_cta {
        D::parse_cta_column_definition(self);
      } else {
        D::parse_non_cta_column_definition(self);
      }

      // Recover unexpected tokens to next comma or closing paren
      if !matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::Comma
          | OreqlSyntaxKind::RParen
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::CustomStatementDelimiter
          | OreqlSyntaxKind::Eof
      ) {
        self.synchronize_schema_item::<D>();
      }

      // Advance past comma separator or break
      if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    // Expect closing paren
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  }


  /// Synchronize past unexpected tokens inside `CREATE TABLE (...)` until `,` or `)`
  #[inline]
  fn synchronize_schema_item<D: DialectParser>(&mut self) {
    self.synchronize_until::<D>(
      OreqlDiagnosticKind::UnexpectedToken,
      |kind| {
        matches!(
          kind,
          OreqlSyntaxKind::Comma | OreqlSyntaxKind::RParen
        )
      },
    );
  }


  /// [Backbone] Parse a column definition in a non-CTAS `CREATE TABLE (...)`, e.g `id INT NOT NULL PRIMARY KEY`
  #[inline]
  pub fn parse_non_cta_column_definition<D: DialectParser>(&mut self) {
    self.builder.start_node();
    D::parse_identifier(self);
    D::parse_data_type(self);
    D::parse_column_constraints(self);
    self.builder.finish_node(OreqlSyntaxKind::ColumnDefinition);
  }


  /// [Backbone] Parse a column definition in a CTAS `CREATE TABLE (...) AS ...`, where the data type is optional
  #[inline]
  pub fn parse_cta_column_definition<D: DialectParser>(
    &mut self,
    column_constraints: &SyntaxDispatchTable,
  ) {
    self.builder.start_node();
    D::parse_identifier(self);
    if !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::Comma
        | OreqlSyntaxKind::RParen
        | OreqlSyntaxKind::Semicolon
        | OreqlSyntaxKind::CustomStatementDelimiter
        | OreqlSyntaxKind::Eof
    ) && column_constraints.match_prefix::<D>(self).is_none()
    {
      D::parse_data_type(self);
    }
    D::parse_column_constraints(self);
    self.builder.finish_node(OreqlSyntaxKind::ColumnDefinition);
  }


  /// [Backbone] Parse all column-level constraints using the dialect's column constraint dispatch table
  #[inline]
  pub fn parse_column_constraints<D: DialectParser>(
    &mut self,
    column_constraints: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(column_constraints);
  }


  /// [Backbone] Parse CTAS / copy clause by dispatching against `create_table_as_clauses`
  #[inline]
  pub fn parse_create_table_as<D: DialectParser>(&mut self, as_clauses: &SyntaxDispatchTable) {
    let Some((entry, matched_count)) = self.match_create_table_as_clause_from::<D>(as_clauses, 0)
    else {
      return;
    };
    if let Some(parse_fn) = entry.parse_fn {
      parse_fn(self);
    } else {
      for _ in 0..matched_count {
        self.eat_next_significant_token::<D>();
      }
    }
  }


  /* Config-driven positions */

  /// [Backbone] Parse prefix modifiers before `TABLE`, e.g `OR REPLACE MULTISET GLOBAL TEMPORARY`
  #[inline]
  pub fn parse_create_table_prefix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }


  /// [Backbone] Parse postfix modifiers after `TABLE`, e.g `IF NOT EXISTS`
  #[inline]
  pub fn parse_create_table_postfix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }


  /// [Backbone] Parse post-name properties before body dispatch
  #[inline]
  pub fn parse_create_table_post_name<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(properties);
  }


  /// [Backbone] Parse post-schema properties after `(columns)`
  #[inline]
  pub fn parse_create_table_post_schema<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(properties);
  }


  /// [Backbone] Parse post-AS properties between `AS` and the CTAS query
  #[inline]
  pub fn parse_create_table_post_as<D: DialectParser>(&mut self, properties: &SyntaxDispatchTable) {
    self.parse_dispatch::<D>(properties);
  }


  /// [Backbone] Parse post-body properties after schema, CTAS, or copy clause
  #[inline]
  pub fn parse_create_table_post_body<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(properties);
  }


  /* Private helpers */

  /// Peek past the balanced `(...)` schema list (and any post-schema properties) to check if a CTAS clause follows
  #[inline]
  fn is_schema_followed_by_ctas<D: DialectParser>(
    &mut self,
    as_clauses: &SyntaxDispatchTable,
  ) -> bool {
    // Scan forward through balanced parens to find schema end
    let mut index = 0usize;
    let mut schema_depth = 0usize;
    let mut entered_schema = false;
    let mut closed_schema = false;
    loop {
      let token_kind = self.peek_nth_token::<D>(index).kind;
      index += 1;
      if token_kind.is_trivia_group() {
        continue;
      }
      match token_kind {
        OreqlSyntaxKind::LParen => {
          schema_depth += 1;
          entered_schema = true;
        }
        OreqlSyntaxKind::RParen => {
          schema_depth = schema_depth.saturating_sub(1);
          if entered_schema && schema_depth == 0 {
            closed_schema = true;
            break;
          }
        }
        OreqlSyntaxKind::Eof
        | OreqlSyntaxKind::Semicolon
        | OreqlSyntaxKind::CustomStatementDelimiter => break,
        _ => {}
      }
    }

    // Check for CTAS clause immediately after closing paren
    if !closed_schema {
      return false;
    }

    if self
      .match_create_table_as_clause_from::<D>(as_clauses, index)
      .is_some()
    {
      return true;
    }

    // Scan beyond `)` past post-schema properties to find CTAS clause
    let mut tail_depth = 0usize;
    loop {
      let token_kind = self.peek_nth_token::<D>(index).kind;
      if token_kind.is_trivia_group() {
        index += 1;
        continue;
      }
      if matches!(
        token_kind,
        OreqlSyntaxKind::Eof
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::CustomStatementDelimiter
      ) {
        return false;
      }
      // Beyond `)`, skip standalone `AS` (e.g `STORED AS PARQUET`) so only a query start after `AS` matches
      if tail_depth == 0
        && token_kind != OreqlSyntaxKind::KeywordAs
        && self
          .match_create_table_as_clause_from::<D>(as_clauses, index)
          .is_some()
      {
        return true;
      }
      match token_kind {
        OreqlSyntaxKind::LParen => tail_depth += 1,
        OreqlSyntaxKind::RParen => tail_depth = tail_depth.saturating_sub(1),
        _ => {}
      }
      index += 1;
    }
  }


  /// Match a `create_table_as_clauses` entry at `start_index`, rejecting table-property `WITH` forms
  #[inline]
  fn match_create_table_as_clause_from<D: DialectParser>(
    &mut self,
    clauses: &SyntaxDispatchTable,
    start_index: usize,
  ) -> Option<(SyntaxDispatchEntry, usize)> {
    let (entry, matched_count) = clauses.match_prefix_from::<D>(self, start_index)?;
    // Guard `[KeywordWith]` against table properties `WITH (...)` and `WITH [NO] DATA`
    let mut index = start_index;
    let first_kind = loop {
      let token_kind = self.peek_nth_token::<D>(index).kind;
      index += 1;
      if !token_kind.is_trivia_group() {
        break token_kind;
      }
    };
    if matched_count == 1 && first_kind == OreqlSyntaxKind::KeywordWith {
      let next_kind = loop {
        let token_kind = self.peek_nth_token::<D>(index).kind;
        index += 1;
        if !token_kind.is_trivia_group() {
          break token_kind;
        }
      };
      if matches!(
        next_kind,
        OreqlSyntaxKind::LParen
          | OreqlSyntaxKind::KeywordNo
          | OreqlSyntaxKind::KeywordData
          | OreqlSyntaxKind::Eof
      ) {
        return None;
      }
    }
    Some((entry, matched_count))
  }
}
