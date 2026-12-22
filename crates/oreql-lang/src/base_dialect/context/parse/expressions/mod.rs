mod handlers;
pub use handlers::TableExpressionConfig;

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::{
  Associativity, DispatchTable, InfixOperator, PostfixOperator, PrefixOperator,
  SyntaxDispatchTable, SyntaxKindMap, SyntaxKindSet,
};
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

pub struct IdentifierConfig<'a> {
  pub allowed_unquoted: &'a SyntaxKindSet,
}

pub struct DataTypeConfig<'a> {
  pub postfix_modifiers: &'a SyntaxDispatchTable,
  pub data_type_keywords: &'a SyntaxKindSet,
  pub nested_type_keywords: &'a SyntaxKindSet,
  pub struct_type_keywords: &'a SyntaxKindSet,
  pub allowed_unquoted: &'a SyntaxKindSet,
  pub allow_space_separated_struct_fields: bool,
}

pub struct ExpressionConfig<'a> {
  pub infix_operators: &'a DispatchTable<InfixOperator>,
  pub prefix_operators: &'a SyntaxKindMap<PrefixOperator>,
  pub postfix_operators: &'a SyntaxKindMap<PostfixOperator>,
  pub prefix_atoms: &'a DispatchTable<PrefixOperator>,
  pub function_tokens: &'a SyntaxKindSet,
  pub allowed_no_paren_function_tokens: &'a SyntaxKindSet,
  pub data_type_keywords: &'a SyntaxKindSet,
  pub allowed_unquoted: &'a SyntaxKindSet,
}

impl ExpressionConfig<'static> {
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      infix_operators: &config.infix_operators,
      prefix_operators: &config.prefix_operator_precedence,
      postfix_operators: &config.postfix_operator_precedence,
      prefix_atoms: &config.expression_prefix_atoms,
      function_tokens: &config.function_tokens,
      allowed_no_paren_function_tokens: &config.allowed_no_paren_function_tokens,
      data_type_keywords: &config.data_type_keywords,
      allowed_unquoted: &config.allowed_unquoted_identifier_tokens,
    }
  }
}

impl ParserContext<'_> {
  /// Check if a token kind can be used as an identifier
  pub fn is_identifier(kind: OreqlSyntaxKind, allowed: &SyntaxKindSet) -> bool {
    kind == OreqlSyntaxKind::Identifier || allowed.contains(kind)
  }

  /// [Backbone] Parse a single identifier (or allowed unquoted identifier keyword), emitting `ExpectedIdentifier` on failure
  pub fn parse_identifier<D: DialectParser>(&mut self, config: &IdentifierConfig) {
    let peek = self.peek_next_significant_token::<D>();
    let kind = peek.kind;
    let start = peek.string.start_byte_offset;
    let end = peek.string.end_byte_offset;
    if Self::is_identifier(kind, config.allowed_unquoted) {
      self.eat_next_significant_token::<D>();
    } else {
      self.emit_error(
        OreqlDiagnosticKind::ExpectedIdentifier,
        start,
        end,
      );
    }
  }

  /// [Backbone] Parse a dotted name reference, emitting bare `Identifier` for single-part names
  /// or `DotExpression` for multi-part names (e.g `db.schema.table`)
  pub fn parse_name_reference<D: DialectParser>(&mut self, config: &IdentifierConfig) {
    let allowed = config.allowed_unquoted;

    // Check if the current token is a valid identifier
    if Self::is_identifier(
      self.next_significant_kind::<D>(),
      allowed,
    ) {
      // Eat the first identifier part
      let checkpoint = self.builder.checkpoint();
      self.eat_next_significant_token::<D>();
      let mut is_dotted = false;

      // Walk dot-separated parts to build a qualified name
      while self.eat_if::<D>(OreqlSyntaxKind::Dot) {
        if !is_dotted {
          is_dotted = true;
          self.builder.start_node_at(checkpoint);
        }
        if Self::is_identifier(
          self.next_significant_kind::<D>(),
          allowed,
        ) {
          self.eat_next_significant_token::<D>();
        } else {
          let peek = self.peek_next_significant_token::<D>();
          let start = peek.string.start_byte_offset;
          let end = peek.string.end_byte_offset;
          self.emit_error(
            OreqlDiagnosticKind::ExpectedIdentifier,
            start,
            end,
          );
          break;
        }
      }

      // Wrap in DotExpression if multi-part
      if is_dotted {
        self.builder.finish_node(OreqlSyntaxKind::DotExpression);
      }
    } else {
      // Not a valid identifier: emit error
      let peek = self.peek_next_significant_token::<D>();
      let start = peek.string.start_byte_offset;
      let end = peek.string.end_byte_offset;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedIdentifier,
        start,
        end,
      );
    }
  }

  /// Parse a DML target table (`INSERT INTO`, `MERGE INTO`): `table_ref [[AS] alias]` without table-valued function calls
  pub fn parse_table_target<D: DialectParser>(&mut self) {
    let table_checkpoint = self.builder.checkpoint();
    D::parse_name_reference(self);
    let has_explicit_as = self.eat_if::<D>(OreqlSyntaxKind::KeywordAs);
    if has_explicit_as
      || D::parser_config()
        .table_alias_tokens
        .contains(self.next_significant_kind::<D>())
    {
      self.builder.start_node_at(table_checkpoint);
      D::parse_identifier(self);
      self
        .builder
        .finish_node(OreqlSyntaxKind::TableAliasExpression);
    }
  }

  /// [Backbone] Parse a table expression: `[LATERAL|UNNEST] table_ref|(subquery) [TABLESAMPLE|PIVOT|UNPIVOT] [AS alias [(cols)]]`
  pub fn parse_table_expression<D: DialectParser>(&mut self, config: &TableExpressionConfig) {
    let table_checkpoint = self.builder.checkpoint();
    // Prefix table expressions (`LATERAL (...)`, `UNNEST(...)`), subquery, or table reference
    if let Some((entry, _)) = config.prefixes.match_prefix::<D>(self)
      && let Some(parse_fn) = entry.parse_fn
    {
      parse_fn(self);
    } else if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      let after_paren = self.get_token_index_of_nth_significant::<D>(1);
      let inner_kind = self.peek_nth_token::<D>(after_paren).kind;
      if matches!(
        inner_kind,
        OreqlSyntaxKind::KeywordSelect
          | OreqlSyntaxKind::KeywordWith
          | OreqlSyntaxKind::KeywordValues
      ) {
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
      } else {
        D::parse_name_reference(self);
      }
    } else {
      // Plain table reference, possibly followed by function call args
      D::parse_name_reference(self);

      // Table-valued function call: `name(...)`
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
        self.builder.start_node_at(table_checkpoint);
        D::parse_function_call_args(self);
        self.builder.finish_node(OreqlSyntaxKind::CallExpression);
      }
    }
    // Postfix table expressions (`TABLESAMPLE (...)`, `PIVOT (...)`, `UNPIVOT (...)`)
    while let Some((entry, _)) = config.postfixes.match_prefix::<D>(self) {
      if let Some(parse_fn) = entry.parse_fn {
        self.builder.start_node_at(table_checkpoint);
        parse_fn(self);
      } else {
        break;
      }
    }
    // Optional alias: `AS name [(col1, col2)]` or bare identifier
    let has_explicit_as = self.eat_if::<D>(OreqlSyntaxKind::KeywordAs);
    let candidate_kind = self.next_significant_kind::<D>();
    let is_bare_alias = !has_explicit_as && {
      let parser_config = D::parser_config();
      // Join prefix keywords (e.g LEFT, NATURAL) are excluded from table_alias_tokens but can
      // still be bare aliases when not followed by another join keyword or JOIN itself
      let is_join_prefix = candidate_kind != OreqlSyntaxKind::KeywordStraightJoin
        && Self::is_identifier(
          candidate_kind,
          &parser_config.allowed_unquoted_identifier_tokens,
        )
        && (parser_config.join_side_keywords.contains(candidate_kind)
          || parser_config.join_kind_keywords.contains(candidate_kind)
          || parser_config.join_method_keywords.contains(candidate_kind));
      if is_join_prefix {
        let after_candidate = self.peek_nth_significant_token::<D>(1).kind;
        let after_is_join = after_candidate == OreqlSyntaxKind::KeywordJoin
          || parser_config.join_side_keywords.contains(after_candidate)
          || parser_config.join_kind_keywords.contains(after_candidate)
          || parser_config.join_method_keywords.contains(after_candidate);
        !after_is_join
      } else {
        config.table_alias_tokens.contains(candidate_kind)
      }
    };
    if has_explicit_as || is_bare_alias {
      self.builder.start_node_at(table_checkpoint);
      D::parse_identifier(self);
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
        self.parse_parenthesized_column_reference_list::<D>();
      }
      self
        .builder
        .finish_node(OreqlSyntaxKind::TableAliasExpression);
    }
    // Postfix table expressions appearing after an alias (`FROM t AS alias TABLESAMPLE (...)`)
    while let Some((entry, _)) = config.postfixes.match_prefix::<D>(self) {
      if let Some(parse_fn) = entry.parse_fn {
        self.builder.start_node_at(table_checkpoint);
        parse_fn(self);
      } else {
        break;
      }
    }
    self.builder.start_node_at(table_checkpoint);
    self.builder.finish_node(OreqlSyntaxKind::TableExpression);
  }

  /// [Backbone] Parse a SQL data type, e.g `INT`, `VARCHAR(255)`, `DECIMAL(10, 2)`, `ARRAY<INT>`, `INT[]`
  pub fn parse_data_type<D: DialectParser>(&mut self, config: &DataTypeConfig) {
    self.builder.start_node();

    // Check if the current token is a valid type name
    let peek = self.peek_next_significant_token::<D>();
    let kind = peek.kind;
    let start = peek.string.start_byte_offset;
    let end = peek.string.end_byte_offset;
    if config.data_type_keywords.contains(kind)
      || Self::is_identifier(kind, config.allowed_unquoted)
    {
      // Eat the base type name
      self.eat_next_significant_token::<D>();

      // Qualified custom type name, e.g `schema.my_enum`
      while self.eat_if::<D>(OreqlSyntaxKind::Dot) {
        D::parse_identifier(self);
      }

      // Optional parenthesized type parameters, e.g `VARCHAR(255)`, `DECIMAL(10, 2)`
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
        D::parse_data_type_parameters(self, kind);
      }

      // Optional angle-bracket type arguments for nested types, e.g `ARRAY<INT>`, `MAP<TEXT, INT>`
      // For struct types, also supports `field_name:TYPE` (Hive/Spark) and `field_name TYPE` (BigQuery/Databricks)
      if config.nested_type_keywords.contains(kind)
        && self.is_at_significant_kind::<D>(OreqlSyntaxKind::Lt)
      {
        let is_struct = config.struct_type_keywords.contains(kind);
        self.eat_next_significant_token::<D>(); // <
        if !matches!(
          self.next_significant_kind::<D>(),
          OreqlSyntaxKind::Gt | OreqlSyntaxKind::DGt
        ) {
          if is_struct {
            D::parse_struct_type_field(self);
          } else {
            D::parse_data_type(self);
          }
          while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
            if is_struct {
              D::parse_struct_type_field(self);
            } else {
              D::parse_data_type(self);
            }
          }
        }
        self.split_next_dgt::<D>();
        self.expect::<D>(
          OreqlSyntaxKind::Gt,
          OreqlDiagnosticKind::ExpectedToken { expected: ">" },
        );
      }

      // Optional array suffix `[]`
      while self.eat_if::<D>(OreqlSyntaxKind::LBracket) {
        self.expect::<D>(
          OreqlSyntaxKind::RBracket,
          OreqlDiagnosticKind::ExpectedToken { expected: "]" },
        );
      }

      // Optional postfix type modifiers, e.g `UNSIGNED`
      self.parse_dispatch::<D>(config.postfix_modifiers);
    } else {
      self.emit_error(
        OreqlDiagnosticKind::ExpectedIdentifier,
        start,
        end,
      );
    }

    self.builder.finish_node(OreqlSyntaxKind::DataType);
  }

  /// [Backbone] Parse parenthesized data type parameters `(...)` inside a `DataType`
  pub fn parse_data_type_parameters<D: DialectParser>(&mut self, _type_kind: OreqlSyntaxKind) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // (
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen) {
      self.parse_comma_separated_expressions::<D>();
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::DataTypeParameter);
  }

  /// [Backbone] Parse a struct field in `STRUCT<field_name:TYPE, ...>` or `STRUCT<field_name TYPE, ...>` syntax
  pub fn parse_struct_type_field<D: DialectParser>(&mut self, config: &DataTypeConfig) {
    let token0 = self.next_significant_kind::<D>();
    let token1 = self.peek_nth_significant_token::<D>(1).kind;
    if token1 == OreqlSyntaxKind::Colon {
      self.builder.start_node();
      D::parse_identifier(self); // field name
      self.eat_next_significant_token::<D>(); // :
      D::parse_data_type(self); // field type
      self.builder.finish_node(OreqlSyntaxKind::ColumnDefinition);
    } else if config.allow_space_separated_struct_fields
      && Self::is_identifier(token0, config.allowed_unquoted)
      && !matches!(
        token1,
        OreqlSyntaxKind::Comma
          | OreqlSyntaxKind::Gt
          | OreqlSyntaxKind::DGt
          | OreqlSyntaxKind::RParen
          | OreqlSyntaxKind::Colon
          | OreqlSyntaxKind::LParen
          | OreqlSyntaxKind::Lt
          | OreqlSyntaxKind::LBracket
          | OreqlSyntaxKind::Dot
          | OreqlSyntaxKind::Eof
      )
    {
      self.builder.start_node();
      D::parse_identifier(self); // field name
      D::parse_data_type(self); // field type
      self.builder.finish_node(OreqlSyntaxKind::ColumnDefinition);
    } else {
      D::parse_data_type(self);
    }
  }

  /// [Backbone] Parse a SQL expression using Pratt parsing
  pub fn parse_expression<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    self.parse_expression_binding_power::<D>(config, 0);
  }

  /// Check whether a token kind is at an expression boundary (cannot continue the expression)
  fn is_expression_boundary(kind: OreqlSyntaxKind) -> bool {
    matches!(
      kind,
      OreqlSyntaxKind::Eof
        | OreqlSyntaxKind::Semicolon
        | OreqlSyntaxKind::CustomStatementDelimiter
        | OreqlSyntaxKind::RParen
        | OreqlSyntaxKind::RBracket
        | OreqlSyntaxKind::RBrace
        | OreqlSyntaxKind::Comma
    )
  }

  /// Parse an expression with a minimum binding power (Pratt core)
  pub fn parse_expression_binding_power<D: DialectParser>(
    &mut self,
    config: &ExpressionConfig,
    min_binding_power: u8,
  ) {
    let expression_checkpoint = self.builder.checkpoint();

    // Parse left-hand side (prefix operator, keyword atom, or plain atom)
    let kind = self.next_significant_kind::<D>();
    if Self::is_expression_boundary(kind) {
      let peek = self.peek_next_significant_token::<D>();
      let start = peek.string.start_byte_offset;
      let end = peek.string.end_byte_offset;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedExpression,
        start,
        end,
      );
      return;
    } else if let Some(prefix_operator) = config.prefix_operators.get(&kind) {
      let power = prefix_operator.precedence;
      self.builder.start_node(); // UnaryExpression
      self.builder.start_node(); // Operator
      self.eat_next_significant_token::<D>();
      self.builder.finish_node(OreqlSyntaxKind::Operator);
      self.parse_expression_binding_power::<D>(config, power);
      self.builder.finish_node(OreqlSyntaxKind::UnaryExpression);
    } else if let Some((entry, _)) = config.prefix_atoms.match_prefix::<D>(self) {
      if let Some(parse_fn) = entry.parse_fn {
        parse_fn(self, config);
      }
    } else {
      D::parse_atom(self);
    }

    // Extend with infix and postfix operators while binding power allows
    loop {
      let kind = self.next_significant_kind::<D>();

      if Self::is_expression_boundary(kind) {
        break;
      }

      // Try infix operators (symbol and keyword)
      if let Some((entry, matched_count)) = config
        .infix_operators
        .match_prefix::<D>(self)
        .filter(|(entry, _)| entry.precedence >= min_binding_power)
      {
        self.builder.start_node_at(expression_checkpoint);
        if let Some(parse_fn) = entry.parse_fn {
          // Custom infix handler (e.g IN, BETWEEN, IS, LIKE)
          parse_fn(self, config);
        } else {
          // Standard binary operator
          self.builder.start_node(); // Operator
          for _ in 0..matched_count {
            self.eat_next_significant_token::<D>();
          }
          self.builder.finish_node(OreqlSyntaxKind::Operator);

          // Compute right-hand binding power based on associativity
          let right_power = match entry.associativity {
            Some(Associativity::Right) => entry.precedence,
            _ => entry.precedence + 1,
          };
          self.parse_expression_binding_power::<D>(config, right_power);
          self.builder.finish_node(OreqlSyntaxKind::BinaryExpression);
        }
        continue;
      }

      // Try postfix operators (function call, subscript, arrow, etc)
      if let Some(postfix_operator) = config.postfix_operators.get(&kind) {
        if postfix_operator.precedence < min_binding_power {
          break;
        }
        self.builder.start_node_at(expression_checkpoint);
        if let Some(parse_fn) = postfix_operator.parse_fn {
          parse_fn(self, config);
        } else {
          match kind {
            OreqlSyntaxKind::LParen => {
              D::parse_function_call_args(self);
              self.builder.finish_node(OreqlSyntaxKind::CallExpression);
            }
            OreqlSyntaxKind::LBracket => {
              self.eat_next_significant_token::<D>(); // [
              D::parse_expression(self);
              self.expect::<D>(
                OreqlSyntaxKind::RBracket,
                OreqlDiagnosticKind::ExpectedToken { expected: "]" },
              );
              self
                .builder
                .finish_node(OreqlSyntaxKind::SubscriptExpression);
            }
            // Arrow `->` and fat arrow `=>` for lambda / JSON access
            OreqlSyntaxKind::Arrow | OreqlSyntaxKind::FatArrow => {
              self.eat_next_significant_token::<D>();
              self.parse_expression_binding_power::<D>(config, postfix_operator.precedence);
              self.builder.finish_node(OreqlSyntaxKind::LambdaExpression);
            }
            _ => {
              // Unknown postfix: wrap in ErrorNode and report
              let peek = self.peek_next_significant_token::<D>();
              let start = peek.string.start_byte_offset;
              let end = peek.string.end_byte_offset;
              self.emit_error(
                OreqlDiagnosticKind::UnexpectedToken,
                start,
                end,
              );
              self.builder.finish_node(OreqlSyntaxKind::ErrorNode);
              break;
            }
          }
        }
        continue;
      }

      break;
    }
  }

  /// [Backbone] Parse an atom expression (literal, identifier, paren, star, placeholder)
  /// Parse a hex literal token: `x'...'` and `X'...'` produce `BlobLiteral`, `0x...` produces `NumberLiteral`
  pub fn parse_hex_literal<D: DialectParser>(&mut self) {
    let token_string = {
      let peek = self.peek_next_significant_token::<D>();
      peek.string
    };
    let is_blob = token_string
      .get(self.string_pool)
      .first()
      .map(|&byte| byte == b'x' || byte == b'X')
      .unwrap_or(false);
    self.builder.start_node();
    self.eat_next_significant_token::<D>();
    if is_blob {
      self.builder.finish_node(OreqlSyntaxKind::BlobLiteral);
    } else {
      self.builder.finish_node(OreqlSyntaxKind::NumberLiteral);
    }
  }

  pub fn parse_atom<D: DialectParser>(&mut self, config: &ExpressionConfig) {
    let kind = self.next_significant_kind::<D>();
    match kind {
      // Numeric literal (decimal, integer)
      OreqlSyntaxKind::Number => {
        self.builder.start_node();
        self.eat_next_significant_token::<D>();
        self.builder.finish_node(OreqlSyntaxKind::NumberLiteral);
      }
      // Hex literal `0xFF` - ISO SQL T661 non-decimal integer literal
      OreqlSyntaxKind::HexString => {
        self.parse_hex_literal::<D>();
      }
      // Binary literal `0b1010` - ISO SQL T661 non-decimal integer literal
      OreqlSyntaxKind::BitString => {
        self.builder.start_node();
        self.eat_next_significant_token::<D>();
        self.builder.finish_node(OreqlSyntaxKind::NumberLiteral);
      }
      // Positional parameter ($1, $2, ...)
      OreqlSyntaxKind::Parameter => {
        self.builder.start_node();
        self.eat_next_significant_token::<D>();
        self
          .builder
          .finish_node(OreqlSyntaxKind::PositionalParameter);
      }
      // String literal
      OreqlSyntaxKind::String
      | OreqlSyntaxKind::HeredocString
      | OreqlSyntaxKind::ByteString
      | OreqlSyntaxKind::NationalString
      | OreqlSyntaxKind::RawString
      | OreqlSyntaxKind::UnicodeString => {
        self.builder.start_node();
        self.eat_next_significant_token::<D>();
        self.builder.finish_node(OreqlSyntaxKind::StringLiteral);
      }
      // Boolean literals
      OreqlSyntaxKind::KeywordTrue | OreqlSyntaxKind::KeywordFalse => {
        self.builder.start_node();
        self.eat_next_significant_token::<D>();
        self.builder.finish_node(OreqlSyntaxKind::BooleanLiteral);
      }
      // NULL literal
      OreqlSyntaxKind::KeywordNull => {
        self.builder.start_node();
        self.eat_next_significant_token::<D>();
        self.builder.finish_node(OreqlSyntaxKind::NullLiteral);
      }
      // Star expression
      OreqlSyntaxKind::Star => {
        self.builder.start_node();
        self.eat_next_significant_token::<D>();
        self.builder.finish_node(OreqlSyntaxKind::StarExpression);
      }
      // Charset introducer `_utf8 'hello'`
      OreqlSyntaxKind::Introducer => {
        self.builder.start_node();
        self.eat_next_significant_token::<D>();
        D::parse_expression(self);
        self
          .builder
          .finish_node(OreqlSyntaxKind::IntroducerExpression);
      }
      // Placeholder `?`, `@param`, `@@session_var`
      OreqlSyntaxKind::Question | OreqlSyntaxKind::SessionParameter => {
        self.builder.start_node();
        self.eat_next_significant_token::<D>();
        self
          .builder
          .finish_node(OreqlSyntaxKind::PlaceholderExpression);
      }
      // Parenthesized expression, tuple `(a, b, ...)`, or scalar subquery `(SELECT ...)`
      OreqlSyntaxKind::LParen => {
        // Peek inside parens to decide subquery vs expression/tuple
        let after_paren = self.get_token_index_of_nth_significant::<D>(1);
        let inner_kind = self.peek_nth_token::<D>(after_paren).kind;

        if matches!(
          inner_kind,
          OreqlSyntaxKind::KeywordSelect | OreqlSyntaxKind::KeywordWith
        ) {
          // Scalar subquery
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
        } else {
          // Parenthesized expression or tuple
          self.builder.start_node();
          self.eat_next_significant_token::<D>(); // (
          let mut is_tuple = false;
          if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen) {
            D::parse_expression(self);
            while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
              is_tuple = true;
              D::parse_expression(self);
            }
          }
          self.expect::<D>(
            OreqlSyntaxKind::RParen,
            OreqlDiagnosticKind::ExpectedToken { expected: ")" },
          );
          let node_kind = if is_tuple {
            OreqlSyntaxKind::TupleExpression
          } else {
            OreqlSyntaxKind::ParenExpression
          };
          self.builder.finish_node(node_kind);
        }
      }
      // No-paren functions (CURRENT_DATE, CURRENT_TIMESTAMP, etc.)
      _ if config.allowed_no_paren_function_tokens.contains(kind) => {
        self.builder.start_node(); // CallExpression
        self.eat_next_significant_token::<D>();
        self.builder.finish_node(OreqlSyntaxKind::CallExpression);
      }
      // Identifier or function keyword: emit as bare token
      _ if Self::is_identifier(kind, config.allowed_unquoted)
        || config.function_tokens.contains(kind) =>
      {
        self.eat_next_significant_token::<D>();
      }
      // Unrecognized token in atom position: emit error without consuming
      _ => {
        let peek = self.peek_next_significant_token::<D>();
        let start = peek.string.start_byte_offset;
        let end = peek.string.end_byte_offset;
        self.emit_error(
          OreqlDiagnosticKind::UnexpectedToken,
          start,
          end,
        );
      }
    }
  }

  /// [Backbone] Parse function call arguments `( [DISTINCT|ALL] arg1, arg2, ... [ORDER BY ...] )`
  pub fn parse_function_call_args<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen));
    self.eat_next_significant_token::<D>(); // (
    // Optional set quantifier (DISTINCT / ALL) for aggregates
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordDistinct | OreqlSyntaxKind::KeywordAll
    ) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>();
      self.builder.finish_node(OreqlSyntaxKind::SetQuantifier);
    }
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen) {
      self.parse_comma_separated_expressions::<D>();
    }
    // Optional post-arg clauses (e.g ORDER BY for aggregates, dialect LIMIT)
    self.parse_dispatch::<D>(&D::parser_config().function_call_post_args);
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  }
}
