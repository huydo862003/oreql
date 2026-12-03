//! Data I/O and database attachment parsers: `COPY`, `LOAD`, `ATTACH`, `DETACH`

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `COPY [INTO] { table [(cols)] | (query) } FROM|TO [PROGRAM] target [options]`
  #[inline]
  pub fn parse_copy_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    // Consume `COPY` and optional `INTO`
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCopy));
    self.eat_next_significant_token::<D>();
    self.eat_if::<D>(OreqlSyntaxKind::KeywordInto);

    // Parse source/target table, `(query)`, or stage string
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // (
      D::parse_dml_query_statement(self);
      self.expect::<D>(
        OreqlSyntaxKind::RParen,
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
      self
        .builder
        .finish_node(OreqlSyntaxKind::SubqueryExpression);
    } else if self.is_at_significant_kind::<D>(OreqlSyntaxKind::String) {
      self.eat_next_significant_token::<D>();
    } else {
      D::parse_table_reference(self);
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
        self.parse_parenthesized_column_reference_list::<D>();
      }
    }

    // Expect mandatory `FROM` or `TO` direction keyword
    if !self.eat_if::<D>(OreqlSyntaxKind::KeywordFrom)
      && !self.eat_if::<D>(OreqlSyntaxKind::KeywordTo)
    {
      let range = self.peek_next_significant_token::<D>().string;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedOneOf {
          expected: "FROM or TO",
        },
        range.start_byte_offset,
        range.end_byte_offset,
      );
    }

    // Parse optional `PROGRAM` and target path/identifier/subquery
    let (program_kind, program_text) = {
      let peek = self.peek_next_significant_token::<D>();
      (peek.kind, peek.string)
    };
    if program_kind == OreqlSyntaxKind::Identifier
      && program_text
        .get(self.string_pool)
        .eq_ignore_ascii_case(b"PROGRAM")
    {
      self.eat_next_significant_token::<D>();
    }
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // (
      D::parse_dml_query_statement(self);
      self.expect::<D>(
        OreqlSyntaxKind::RParen,
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
      self
        .builder
        .finish_node(OreqlSyntaxKind::SubqueryExpression);
    } else if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::String | OreqlSyntaxKind::Identifier
    ) {
      self.eat_next_significant_token::<D>();
    }

    // Parse post-target clauses via dispatch table
    D::parse_copy_post_target(self);
    self.builder.finish_node(OreqlSyntaxKind::CopyStatement);
  }

  /// [Backbone] Parse post-target clauses for COPY
  #[inline]
  pub fn parse_copy_post_target<D: DialectParser>(&mut self, clauses: &SyntaxDispatchTable) {
    self.parse_repeatable_dispatch::<D>(clauses);
  }

  /// [Backbone] Parse `ATTACH [DATABASE] expr [AS alias]`
  #[inline]
  pub fn parse_attach_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    // Consume `ATTACH` and optional `DATABASE`
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAttach));
    self.eat_next_significant_token::<D>();
    self.eat_if::<D>(OreqlSyntaxKind::KeywordDatabase);
    // Parse target expression and optional `AS alias`
    D::parse_expression(self);
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordAs) {
      D::parse_identifier(self);
    }
    self.builder.finish_node(OreqlSyntaxKind::AttachStatement);
  }

  /// [Backbone] Parse `DETACH [DATABASE] [IF EXISTS] name`
  #[inline]
  pub fn parse_detach_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    // Consume `DETACH`, optional `DATABASE`, and optional `IF EXISTS`
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDetach));
    self.eat_next_significant_token::<D>();
    self.eat_if::<D>(OreqlSyntaxKind::KeywordDatabase);
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordIf) {
      self.expect::<D>(
        OreqlSyntaxKind::KeywordExists,
        OreqlDiagnosticKind::ExpectedToken { expected: "EXISTS" },
      );
    }
    // Parse database alias identifier
    D::parse_identifier(self);
    self.builder.finish_node(OreqlSyntaxKind::DetachStatement);
  }

  /// [Backbone] Parse `LOAD [options] expr [INTO [TABLE] target]`
  #[inline]
  pub fn parse_load_statement<D: DialectParser>(&mut self, config: &LoadConfig<'_>) {
    self.builder.start_node();
    // Consume `LOAD` and dispatch leading options
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordLoad));
    self.eat_next_significant_token::<D>();
    self.parse_repeatable_dispatch::<D>(config.prefix_modifiers);
    // Parse source path/expression and optional `INTO [TABLE] target`
    if !Self::is_at_command_end(self.next_significant_kind::<D>()) {
      D::parse_expression(self);
    }
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordInto) {
      self.eat_if::<D>(OreqlSyntaxKind::KeywordTable);
      D::parse_table_reference(self);
    }
    self.builder.finish_node(OreqlSyntaxKind::LoadStatement);
  }

  /// [Dispatch handler] Parse `INTO expr` (e.g SQLite `VACUUM main INTO 'file'`)
  #[inline]
  pub(crate) fn parse_into_expression<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordInto));
    self.eat_next_significant_token::<D>(); // INTO
    D::parse_expression(self);
  }
}

#[derive(Clone, Copy)]
pub struct LoadConfig<'a> {
  pub prefix_modifiers: &'a SyntaxDispatchTable,
}

impl LoadConfig<'static> {
  /// Construct a `LoadConfig` from a dialect's parser config
  #[inline]
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      prefix_modifiers: &config.load_prefix_modifiers,
    }
  }
}
