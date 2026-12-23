use crate::OreqlSyntaxKind;
use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;

impl ParserContext<'_> {
  /// [Backbone] Parse `CREATE CHARACTER SET name [AS] [GET existing] [COLLATE collation]`
  ///
  /// ISO SQL E021-01 user-defined character sets
  #[inline]
  pub fn parse_create_character_set<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // CREATE
    // CHARACTER SET (two tokens, CHARACTER might be KeywordChar)
    self.eat_next_significant_token::<D>(); // CHARACTER / CHAR
    self.eat_if::<D>(OreqlSyntaxKind::KeywordSet); // SET
    D::parse_name_reference(self);
    self.eat_if::<D>(OreqlSyntaxKind::KeywordAs);
    // Optional GET existing_character_set
    if self
      .next_significant_kind::<D>()
      .is_can_be_identifier_group()
    {
      let kind = self.next_significant_kind::<D>();
      if kind == OreqlSyntaxKind::KeywordGet {
        self.eat_next_significant_token::<D>(); // GET
        D::parse_name_reference(self);
      }
    }
    // Optional COLLATE collation_name
    if self.next_significant_kind::<D>() == OreqlSyntaxKind::KeywordCollate {
      self.eat_next_significant_token::<D>(); // COLLATE
      D::parse_name_reference(self);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::CreateCharacterSetStatement);
  }

  /// [Backbone] Parse `CREATE COLLATION name FOR charset FROM base [NO PAD | PAD SPACE]`
  ///
  /// ISO SQL collation definition
  #[inline]
  pub fn parse_create_collation<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // CREATE
    self.eat_next_significant_token::<D>(); // COLLATION
    D::parse_name_reference(self);
    // FOR charset_name
    if self.next_significant_kind::<D>() == OreqlSyntaxKind::KeywordFor {
      self.eat_next_significant_token::<D>(); // FOR
      D::parse_name_reference(self);
    }
    // FROM existing_collation
    if self.next_significant_kind::<D>() == OreqlSyntaxKind::KeywordFrom {
      self.eat_next_significant_token::<D>(); // FROM
      D::parse_name_reference(self);
    }
    // Optional: NO PAD | PAD SPACE
    while self
      .next_significant_kind::<D>()
      .is_can_be_identifier_group()
    {
      self.eat_next_significant_token::<D>();
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::CreateCollationStatement);
  }
}
