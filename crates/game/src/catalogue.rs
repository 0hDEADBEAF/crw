use chrono::NaiveDate;

include!(concat!(env!("OUT_DIR"), "/catalogue_types.rs"));

#[repr(u8)]
pub enum CardType {
    Action,
    Attack,
    Curse,
    Reaction,
    Treasure,
    Victory,
}

#[repr(u8)]
pub enum PurposeType {
    Basic,
    Kingdom,
}

pub struct Art {
    pub artists: &'static [&'static str],
    pub image_name: &'static str,
}

pub struct Reaction {
    pub conditions: &'static [&'static str],
    pub effects: &'static [&'static str],
}

pub struct Expansion {
    pub edition_name: &'static str,
    pub name: &'static str,
    pub cover: Art,
    pub release_date: NaiveDate,
}

pub struct Card {
    pub name: &'static str,
    pub art: Art,
    pub cost: u8,
    pub effects: &'static [&'static str],
    pub expansion_id: ExpansionId,
    pub purpose: PurposeType,
    pub reaction: Option<Reaction>,
    pub types: &'static [CardType],
}

include!(concat!(env!("OUT_DIR"), "/catalogue_data.rs"));

pub fn expansion(id: ExpansionId) -> &'static Expansion {
    return &EXPANSIONS[id as usize];
}

pub fn card(id: CardId) -> &'static Card {
    return &CARDS[id as usize];
}
