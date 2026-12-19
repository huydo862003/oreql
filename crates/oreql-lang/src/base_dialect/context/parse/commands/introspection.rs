//! Introspection, cursor, and metadata command parsers: `SHOW`, `EXECUTE`, `FETCH`, `COMMENT ON`

use crate::base_dialect::context::ParserContext;
use crate::base_dialect::{DialectParser, ObjectHandlerConfig, ObjectTargetKind};
use crate::types::{SyntaxDispatchTable, SyntaxKindSet};
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `SHOW [1] subject [2]`
  ///
  /// - [1] prefix modifiers, e.g `FULL`, `TERSE`, `EXTENDED`
  /// - [2] trailing clauses via `show_post_subject`, e.g `FROM`/`IN`, `LIKE`, `WHERE`, `LIMIT`, `OFFSET`
  #[inline]
  pub fn parse_show_statement<D: DialectParser>(&mut self, config: &ShowConfig<'_>) {
    self.builder.start_node();
    // Consume `SHOW` keyword and optional prefix modifiers
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordShow));
    self.eat_next_significant_token::<D>();

    // Parse prefix modifiers and subject via dispatch table
    D::parse_show_prefix_modifier(self);
    if let Some((entry, matched_count)) = config.subjects.match_prefix::<D>(self) {
      if let Some(parse_fn) = entry.parse_fn {
        parse_fn(self);
      } else {
        for _ in 0..matched_count {
          self.eat_next_significant_token::<D>();
        }
      }
    } else if !Self::is_at_command_end(self.next_significant_kind::<D>()) {
      // Fallback: consume unrecognized subject tokens until post-subject clause or end
      while !Self::is_at_command_end(self.next_significant_kind::<D>())
        && config.post_subject.match_prefix::<D>(self).is_none()
      {
        self.eat_next_significant_token::<D>();
      }
    } else {
      let range = self.peek_next_significant_token::<D>().string;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedOneOf {
          expected: "SHOW subject",
        },
        range.start_byte_offset,
        range.end_byte_offset,
      );
    }

    // Parse trailing SHOW clauses via dispatch table
    D::parse_show_post_subject(self);
    self.builder.finish_node(OreqlSyntaxKind::ShowStatement);
  }

  /// [Backbone] Parse prefix modifiers after `SHOW`, e.g `FULL`, `TERSE`
  #[inline]
  pub fn parse_show_prefix_modifier<D: DialectParser>(&mut self, modifiers: &SyntaxDispatchTable) {
    self.parse_repeatable_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse trailing clauses for `SHOW`, e.g `FROM`, `IN`, `LIKE`, `WHERE`, `LIMIT`, `OFFSET`
  #[inline]
  pub fn parse_show_post_subject<D: DialectParser>(&mut self, clauses: &SyntaxDispatchTable) {
    self.parse_repeatable_dispatch::<D>(clauses);
  }

  /// [Dispatch handler] Parse `CREATE [MATERIALIZED] <object> target` subject for `SHOW CREATE`
  #[inline]
  pub(crate) fn parse_show_create_subject<D: DialectParser>(
    &mut self,
    showable_objects: &SyntaxKindSet,
  ) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCreate));
    self.eat_next_significant_token::<D>(); // CREATE
    self.eat_if::<D>(OreqlSyntaxKind::KeywordMaterialized);
    if showable_objects.contains(self.next_significant_kind::<D>()) {
      self.eat_next_significant_token::<D>();
    }
    D::parse_table_reference(self);
  }

  /// [Dispatch handler] Parse `FROM target` (wrapped in `FromClause`) or `IN target` in `SHOW`
  #[inline]
  pub(crate) fn parse_show_in_or_from<D: DialectParser>(&mut self) {
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordFrom | OreqlSyntaxKind::KeywordIn
    ));
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFrom) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // FROM
      D::parse_table_reference(self);
      self.builder.finish_node(OreqlSyntaxKind::FromClause);
    } else {
      self.eat_next_significant_token::<D>(); // IN
      D::parse_table_reference(self);
    }
  }

  /// [Dispatch handler] Parse `LIKE expr` in `SHOW`
  #[inline]
  pub(crate) fn parse_show_like<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordLike));
    self.eat_next_significant_token::<D>(); // LIKE
    D::parse_expression(self);
  }

  /// [Backbone] Parse `EXECUTE { IMMEDIATE expr [INTO ...] [USING ...] | proc [(args)] }`
  #[inline]
  pub fn parse_execute_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    // Consume `EXECUTE` keyword
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordExecute));
    self.eat_next_significant_token::<D>();

    // Parse `IMMEDIATE` dynamic SQL or procedure/prepared-statement call
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordImmediate) {
      D::parse_expression(self);
      if self.eat_if::<D>(OreqlSyntaxKind::KeywordInto) {
        self.parse_comma_separated_expressions::<D>();
      }
      if self.eat_if::<D>(OreqlSyntaxKind::KeywordUsing) {
        self.parse_comma_separated_expressions::<D>();
      }
    } else {
      D::parse_function_reference(self);
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
        self.parse_parenthesized_expression_list::<D>();
      } else if !Self::is_at_command_end(self.next_significant_kind::<D>()) {
        self.parse_comma_separated_expressions::<D>();
      }
    }

    self.builder.finish_node(OreqlSyntaxKind::ExecuteStatement);
  }

  /// [Backbone] Parse `FETCH [direction] [FROM|IN] cursor`
  #[inline]
  pub fn parse_fetch_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    // Consume `FETCH` keyword
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFetch));
    self.eat_next_significant_token::<D>();

    // Parse optional fetch direction (`NEXT`, `PRIOR`, `FIRST`, `LAST`, `ALL`, `FORWARD`, `BACKWARD`, `ABSOLUTE`, `RELATIVE`) and count
    let dir_kind = self.next_significant_kind::<D>();
    if matches!(
      dir_kind,
      OreqlSyntaxKind::KeywordNext
        | OreqlSyntaxKind::KeywordPrior
        | OreqlSyntaxKind::KeywordFirst
        | OreqlSyntaxKind::KeywordLast
        | OreqlSyntaxKind::KeywordAll
        | OreqlSyntaxKind::Number
    ) {
      self.eat_next_significant_token::<D>();
    } else if matches!(
      dir_kind,
      OreqlSyntaxKind::KeywordForward
        | OreqlSyntaxKind::KeywordBackward
        | OreqlSyntaxKind::KeywordAbsolute
        | OreqlSyntaxKind::KeywordRelative
    ) {
      self.eat_next_significant_token::<D>();
      if matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::KeywordAll | OreqlSyntaxKind::Number | OreqlSyntaxKind::Minus
      ) {
        if self.eat_if::<D>(OreqlSyntaxKind::Minus) {
          self.expect::<D>(
            OreqlSyntaxKind::Number,
            OreqlDiagnosticKind::ExpectedOneOf { expected: "number" },
          );
        } else {
          self.eat_next_significant_token::<D>();
        }
      }
    }

    // Consume optional `FROM|IN` and parse cursor name
    if !self.eat_if::<D>(OreqlSyntaxKind::KeywordFrom) {
      self.eat_if::<D>(OreqlSyntaxKind::KeywordIn);
    }
    D::parse_identifier(self);

    // Optional `INTO target [, ...]`
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordInto) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // INTO
      D::parse_expression(self);
      while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        D::parse_expression(self);
      }
      self.builder.finish_node(OreqlSyntaxKind::IntoClause);
    }

    self.builder.finish_node(OreqlSyntaxKind::FetchStatement);
  }

  /// [Backbone] Parse `COMMENT ON <object> target IS { expr | NULL }` via `comment_objects` dispatch table
  #[inline]
  pub fn parse_comment_statement<D: DialectParser>(&mut self, config: &CommentConfig<'_>) {
    self.builder.start_node();
    // Consume `COMMENT` and expect `ON`
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordComment));
    self.eat_next_significant_token::<D>();
    self.expect::<D>(
      OreqlSyntaxKind::KeywordOn,
      OreqlDiagnosticKind::ExpectedToken { expected: "ON" },
    );

    // Dispatch object kind (`TABLE`, `COLUMN`, `VIEW`, `SCHEMA`, etc)
    if let Some((entry, _)) = config.objects.match_prefix::<D>(self)
      && let Some(parse_fn) = entry.parse_fn
    {
      parse_fn(self);
      return;
    }

    // Emit diagnostic and recover unknown target without duplicate error
    let range = self.peek_next_significant_token::<D>().string;
    self.emit_error(
      OreqlDiagnosticKind::ExpectedOneOf {
        expected: "TABLE, COLUMN, VIEW, INDEX, SCHEMA, DATABASE, or FUNCTION",
      },
      range.start_byte_offset,
      range.end_byte_offset,
    );
    self.consume_error_tokens_until::<D>(|_| false);
    self.builder.finish_node(OreqlSyntaxKind::ErrorNode);
  }

  /// [Dispatch handler] Parse `<object_tokens> target IS expr` body for `COMMENT ON`
  #[inline]
  pub fn parse_comment_object<D: DialectParser>(&mut self, config: &ObjectHandlerConfig) {
    debug_assert!(config.prefix_tokens > 0);
    for _ in 0..config.prefix_tokens {
      self.eat_next_significant_token::<D>();
    }

    if config.node_kind == OreqlSyntaxKind::CommentColumnStatement {
      self.builder.start_node();
      D::parse_identifier(self);
      while self.eat_if::<D>(OreqlSyntaxKind::Dot) {
        D::parse_identifier(self);
      }
      self.builder.finish_node(OreqlSyntaxKind::ColumnReference);
    } else {
      match config.target_kind {
        ObjectTargetKind::TableList | ObjectTargetKind::Table => {
          D::parse_table_reference(self);
        }
        ObjectTargetKind::Schema => {
          D::parse_schema_reference(self);
        }
        ObjectTargetKind::Database => {
          D::parse_database_reference(self);
        }
        ObjectTargetKind::Function => {
          D::parse_function_reference(self);
          if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
            self.parse_parenthesized_expression_list::<D>();
          }
        }
        ObjectTargetKind::Type => {
          D::parse_type_reference(self);
        }
      }
    }

    self.expect::<D>(
      OreqlSyntaxKind::KeywordIs,
      OreqlDiagnosticKind::ExpectedToken { expected: "IS" },
    );
    D::parse_expression(self);

    self.builder.finish_node(config.node_kind);
  }
}

#[derive(Clone, Copy)]
pub struct ShowConfig<'a> {
  pub subjects: &'a SyntaxDispatchTable,
  pub post_subject: &'a SyntaxDispatchTable,
}

impl ShowConfig<'static> {
  /// Construct a `ShowConfig` from a dialect's parser config
  #[inline]
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      subjects: &config.show_subjects,
      post_subject: &config.show_post_subject,
    }
  }
}

#[derive(Clone, Copy)]
pub struct CommentConfig<'a> {
  pub objects: &'a SyntaxDispatchTable,
}

impl CommentConfig<'static> {
  /// Construct a `CommentConfig` from a dialect's parser config
  #[inline]
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      objects: &config.comment_objects,
    }
  }
}
