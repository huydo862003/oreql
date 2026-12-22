mod clauses;
mod handlers;

pub use clauses::{FromTablesConfig, WithClauseConfig};

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::{DispatchTable, InfixOperator, SyntaxDispatchTable, SyntaxKindSet};
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

#[derive(Clone, Copy)]
pub struct SelectConfig<'a> {
  pub post_select_clauses: &'a SyntaxDispatchTable,
  pub post_from_clauses: &'a SyntaxDispatchTable,
}

impl SelectConfig<'static> {
  /// Construct a `SelectConfig` from a dialect's parser config
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      post_select_clauses: &config.select_post_select_clauses,
      post_from_clauses: &config.select_post_from_clauses,
    }
  }
}

#[derive(Clone, Copy)]
pub struct SelectItemConfig<'a> {
  pub table_alias_tokens: &'a SyntaxKindSet,
  pub star_modifiers: &'a SyntaxDispatchTable,
  /// Infix operators used to skip the identifier fast path when the next token starts an infix expression
  pub infix_operators: &'a DispatchTable<InfixOperator>,
}

impl SelectItemConfig<'static> {
  /// Construct a `SelectItemConfig` from a dialect's parser config
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      table_alias_tokens: &config.table_alias_tokens,
      star_modifiers: &config.select_star_modifiers,
      infix_operators: &config.infix_operators,
    }
  }
}

impl ParserContext<'_> {
  /// [Backbone] Parse `SELECT [modifiers] exprs [INTO ...] [FROM ...] [clauses...]` or `FROM`-first `FROM ... [SELECT ...] [clauses...]`
  pub fn parse_select<D: DialectParser>(&mut self, config: &SelectConfig) {
    let checkpoint = self.builder.checkpoint();
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWith) {
      D::parse_with_clause(self);
    }
    self.parse_select_body_at::<D>(checkpoint, config);
  }

  /// Parse the `SELECT ... [INTO ...] [FROM ...] [clauses...]` or `FROM`-first body starting at `checkpoint`
  pub(crate) fn parse_select_body_at<D: DialectParser>(
    &mut self,
    checkpoint: usize,
    config: &SelectConfig,
  ) {
    self.builder.start_node_at(checkpoint);

    // Dispatch based on whether the query starts with FROM or SELECT
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFrom) {
      // DuckDB FROM-first query: `FROM table [SELECT ...] [clauses...] [SELECT ...] [clauses...]`
      D::parse_from_clause(self);
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSelect) {
        D::parse_select_clause(self);
        self.parse_dispatch::<D>(config.post_select_clauses);
        self.parse_dispatch::<D>(config.post_from_clauses);
      } else {
        self.parse_dispatch::<D>(config.post_from_clauses);
        if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSelect) {
          D::parse_select_clause(self);
          self.parse_dispatch::<D>(config.post_select_clauses);
          self.parse_dispatch::<D>(config.post_from_clauses);
        }
      }
    } else if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSelect) {
      // Standard SELECT-first query
      D::parse_select_clause(self);
      self.parse_dispatch::<D>(config.post_select_clauses);
      D::parse_from_clause(self);
      self.parse_dispatch::<D>(config.post_from_clauses);
    } else {
      // Neither SELECT nor FROM found: emit error
      let range = self.peek_next_significant_token::<D>().string;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedToken { expected: "SELECT" },
        range.start_byte_offset,
        range.end_byte_offset,
      );
    }
    self.synchronize_select_trailing_tokens::<D>();
    self.builder.finish_node(OreqlSyntaxKind::SelectStatement);
  }

  /// [Backbone] Parse `TABLE table_name [ORDER BY ...] [LIMIT ...] [OFFSET ...] [FETCH ...]`
  pub fn parse_table_statement<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordTable));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // TABLE
    D::parse_name_reference(self);
    self.parse_dispatch::<D>(&D::parser_config().set_operation_post_clauses);
    self.builder.finish_node(OreqlSyntaxKind::TableStatement);
  }

  /// Wrap unexpected trailing tokens inside a `SELECT` statement, stopping at set-operation / subquery / newline-statement boundaries
  pub(crate) fn synchronize_select_trailing_tokens<D: DialectParser>(&mut self) {
    let should_stop = |kind: OreqlSyntaxKind| {
      let config = D::parser_config();
      config.statement_end_tokens.contains(kind)
        || config.select_trailing_stop_tokens.contains(kind)
    };
    let next_kind = self.next_significant_kind::<D>();
    if should_stop(next_kind) {
      return;
    }
    // Leave `CREATE [MATERIALIZED] VIEW ... AS SELECT ... WITH [NO] DATA / WITH CHECK OPTION /
    // WITH [NO] SCHEMA BINDING` for the view parser
    if next_kind == OreqlSyntaxKind::KeywordWith {
      let after_with = self.get_token_index_of_nth_significant::<D>(1);
      if matches!(
        self.peek_nth_token::<D>(after_with).kind,
        OreqlSyntaxKind::KeywordCheck
          | OreqlSyntaxKind::KeywordData
          | OreqlSyntaxKind::KeywordNo
          | OreqlSyntaxKind::KeywordLocal
          | OreqlSyntaxKind::KeywordCascaded
          | OreqlSyntaxKind::KeywordSchema
      ) {
        return;
      }
    }
    // Leave a new statement starting on a new line for `parse_statement` to emit `ExpectedToken(";")`
    if self.has_newline_before_next_significant::<D>()
      && matches!(
        next_kind,
        OreqlSyntaxKind::KeywordSelect
          | OreqlSyntaxKind::KeywordWith
          | OreqlSyntaxKind::KeywordInsert
          | OreqlSyntaxKind::KeywordUpdate
          | OreqlSyntaxKind::KeywordDelete
          | OreqlSyntaxKind::KeywordMerge
          | OreqlSyntaxKind::KeywordCreate
          | OreqlSyntaxKind::KeywordAlter
          | OreqlSyntaxKind::KeywordDrop
          | OreqlSyntaxKind::KeywordTruncate
          | OreqlSyntaxKind::KeywordGrant
          | OreqlSyntaxKind::KeywordRevoke
          | OreqlSyntaxKind::KeywordBegin
          | OreqlSyntaxKind::KeywordCommit
          | OreqlSyntaxKind::KeywordRollback
          | OreqlSyntaxKind::KeywordExplain
      )
    {
      return;
    }
    self.synchronize_until::<D>(
      OreqlDiagnosticKind::UnexpectedToken,
      should_stop,
    );
  }

  /// [Backbone] Parse `SELECT [DISTINCT|ALL] [TOP n] expr [AS alias], ...`
  pub fn parse_select_clause<D: DialectParser>(&mut self, clause_modifiers: &SyntaxDispatchTable) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSelect));
    self.eat_next_significant_token::<D>(); // SELECT
    // Optional modifiers (DISTINCT [ON (...)], ALL, TOP n [PERCENT] [WITH TIES])
    self.parse_dispatch::<D>(clause_modifiers);
    // TRANSFORM(...) USING 'script' AS (...) replaces the item list in Hive/Spark
    if let Some(transform_handler) = D::parser_config().select_transform_handler
      && self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordTransform) {
        transform_handler(self);
        self.builder.finish_node(OreqlSyntaxKind::SelectClause);
        return;
      }
    // Comma-separated select items wrapped in SelectList
    self.builder.start_node();
    D::parse_select_item(self);
    while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      D::parse_select_item(self);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::SelectExpressionList);
    self.builder.finish_node(OreqlSyntaxKind::SelectClause);
  }

  /// [Backbone] Parse a single select item: `expr [EXCEPT|EXCLUDE|REPLACE (...)] [AS alias]`
  pub fn parse_select_item<D: DialectParser>(&mut self, config: &SelectItemConfig) {
    let item_checkpoint = self.builder.checkpoint();
    let kind = self.next_significant_kind::<D>();

    // Fast path: simple identifier or dotted reference
    if kind == OreqlSyntaxKind::Identifier {
      let next = self.peek_nth_significant_token::<D>(1).kind;
      let next_idx = self.get_token_index_of_nth_significant::<D>(1);
      let next_starts_infix = config
        .infix_operators
        .match_prefix_from::<D>(self, next_idx)
        .is_some();
      if next == OreqlSyntaxKind::Dot
        || (!next.is_single_operator_group()
          && !next_starts_infix
          && !matches!(
            next,
            OreqlSyntaxKind::LParen | OreqlSyntaxKind::LBracket
          ))
      {
        // Emit bare token or build DotExpression / QualifiedStarExpression for `t.*`
        let col_checkpoint = self.builder.checkpoint();
        self.eat_next_significant_token::<D>();
        let mut is_star = false;
        let mut is_dotted = false;

        // Walk dot-separated parts
        while self.eat_if::<D>(OreqlSyntaxKind::Dot) {
          if !is_dotted {
            is_dotted = true;
            self.builder.start_node_at(col_checkpoint);
          }
          if self.eat_if::<D>(OreqlSyntaxKind::Star) {
            is_star = true;
            break;
          }
          D::parse_identifier(self);
        }

        // Finish the appropriate node kind
        if is_star {
          self
            .builder
            .finish_node(OreqlSyntaxKind::QualifiedStarExpression);
        } else if is_dotted {
          self.builder.finish_node(OreqlSyntaxKind::DotExpression);
          // If immediately followed by `(`, this is a dotted function call (e.g. ML.PREDICT(...), AI.GENERATE_TEXT(...))
          if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
            self.builder.start_node_at(col_checkpoint);
            self.parse_function_call_args::<D>();
            self.builder.finish_node(OreqlSyntaxKind::CallExpression);
          }
        }
      } else {
        // General case: identifier followed by operator or function call
        D::parse_expression(self);
      }
    } else {
      // General case: non-identifier expression
      D::parse_expression(self);
    }

    // Optional star-item modifiers (`* EXCEPT (...)`, `* EXCLUDE (...)`, `* REPLACE (...)`)
    while let Some((entry, _)) = config.star_modifiers.match_prefix::<D>(self) {
      // Do not mistake set-operation `EXCEPT [ALL|DISTINCT] SELECT/(SELECT ...)` for `* EXCEPT (cols)`
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordExcept) {
        let after_except = self.get_token_index_of_nth_significant::<D>(1);
        if self.peek_nth_token::<D>(after_except).kind != OreqlSyntaxKind::LParen {
          break;
        }
        let inside_paren = self.get_token_index_of_nth_significant::<D>(2);
        if matches!(
          self.peek_nth_token::<D>(inside_paren).kind,
          OreqlSyntaxKind::KeywordSelect | OreqlSyntaxKind::KeywordWith
        ) {
          break;
        }
      }
      if let Some(parse_fn) = entry.parse_fn {
        self.builder.start_node_at(item_checkpoint);
        parse_fn(self);
      } else {
        break;
      }
    }
    // Optional alias: `AS name` or bare identifier
    let has_explicit_as = self.eat_if::<D>(OreqlSyntaxKind::KeywordAs);
    if has_explicit_as
      || config
        .table_alias_tokens
        .contains(self.next_significant_kind::<D>())
    {
      self.builder.start_node_at(item_checkpoint);
      D::parse_identifier(self);
      self.builder.finish_node(OreqlSyntaxKind::AliasExpression);
    }
  }
}
