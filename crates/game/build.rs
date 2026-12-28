//! This script will generate the catalogue
//! from data.json, during pre-compilation.
//! This allows the data of the game (cards,
//! expansions, etc) to be available at
//! compile-time, from the Rust code.

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use serde::{Deserialize, Deserializer, de::Error};
use std::{fs, path::Path};

fn deserialize_month_year<'de, D>(deserializer: D) -> Result<DateTime<Utc>, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;

    let date = NaiveDate::parse_from_str(&format!("1 {s}"), "%d %B %Y")
        .map_err(|e| D::Error::custom(format!("invalid release date {s:?}: {e}")))?;
    Ok(date.and_hms_opt(0, 0, 0).unwrap().and_utc())
}

#[derive(Deserialize, Clone)]
struct Art {
    pub artists: Vec<String>,
    pub image_name: String,
}

impl Art {
    pub fn to_src(&self) -> String {
        let artists = self
            .artists
            .iter()
            .map(|artist| format!("\"{artist}\""))
            .collect::<Vec<String>>()
            .join(",");
        return format!(
            "Art {{\n\
                \tartists: &[{artists}],\n\
                \timage_name: \"{image_name}\"\n\
            }}",
            image_name = self.image_name
        );
    }
}

#[derive(Deserialize, Clone)]
struct Expansion {
    pub editions: Vec<ExpansionEdition>,
    pub name: String,
}

impl Expansion {
    fn to_src(&self) -> String {
        let editions = self
            .editions
            .iter()
            .map(|edition| return edition.to_src(&self.name))
            .collect::<Vec<String>>()
            .join(",\n");
        return editions;
    }
}

#[derive(Deserialize, Clone)]
struct ExpansionEdition {
    pub cover: Art,
    pub name: String,
    #[serde(deserialize_with = "deserialize_month_year")]
    pub release_date: DateTime<Utc>,
}

impl ExpansionEdition {
    pub fn to_src(
        &self,
        set_name: &str,
    ) -> String {
        return format!(
            "Expansion {{\n\
                \tedition_name: \"{name}\",\n\
                \tname: \"{set_name}\",\n\
                \tcover:\n {art},\n\
                \trelease_date: NaiveDate::from_ymd_opt({year}, {month}, 1).unwrap()\n\
            }}",
            name = self.name,
            art = indent(&self.cover.to_src(), 2),
            year = self.release_date.year(),
            month = self.release_date.month()
        );
    }
}

#[derive(Deserialize)]
struct Reaction {
    pub conditions: Vec<String>,
    pub effects: Vec<String>,
}

impl Reaction {
    pub fn to_src(&self) -> String {
        let conditions = self
            .conditions
            .iter()
            .map(|condition| format!("\t\t\"{}\"", condition))
            .collect::<Vec<String>>()
            .join(",\n");
        let effects = self
            .effects
            .iter()
            .map(|condition| format!("\t\t\"{}\"", condition))
            .collect::<Vec<String>>()
            .join(",\n");
        return format!(
            "Reaction {{\n\
                \tconditions: &[\n{conditions}\n\t],\n\
                \teffects: &[\n{effects}\n\t]\n\
        }}"
        );
    }
}

/// This structure represent all information
/// related to a Dominion card.
#[derive(Deserialize)]
struct Card {
    pub name: String,
    /// The name of the card.
    pub cost: u8,
    pub purpose: String,
    pub types: Vec<String>,
    pub effects: Vec<String>,
    pub expansion_name: String,
    pub expansion_edition: String,
    pub art: Art,
    pub reaction: Option<Reaction>,
}

impl Card {
    pub fn to_src(&self) -> String {
        let effects = self
            .effects
            .iter()
            .map(|effect| return indent(&format!("\"{effect}\""), 2))
            .collect::<Vec<String>>()
            .join(",\n");
        let types = self
            .types
            .iter()
            .map(|card_type| {
                return indent(
                    &format!("CardType::{}", transform_to_pascal_case(&card_type)),
                    2,
                );
            })
            .collect::<Vec<String>>()
            .join(",\n");
        let expansion_suffix = transform_to_pascal_case(&self.expansion_edition);
        let expansion_id = format!("{}{}", self.expansion_name, expansion_suffix);
        let purpose = transform_to_pascal_case(&self.purpose);
        let reaction = self.reaction.as_ref().map_or_else(
            || "None".to_string(),
            |reaction| format!("Some(\n{}\n\t)", indent(&reaction.to_src(), 2)),
        );
        return format!(
            "Card {{\n\
                        \tname: \"{name}\",\n\
                        \tart:\n{art},\n\
                        \tcost: {cost},\n\
                        \teffects: &[\n{effects}\n\t],\n\
                        \texpansion_id: ExpansionId::{expansion_id},\n\
                        \tpurpose: PurposeType::{purpose},\n\
                        \treaction: {reaction},\n\
                        \ttypes: &[\n{types}\n\t],\n\
                    }}",
            name = self.name,
            art = indent(&self.art.to_src(), 2),
            cost = self.cost
        );
    }
}

#[derive(Deserialize)]
struct Catalogue {
    pub cards: Vec<Card>,
    pub expansions: Vec<Expansion>,
}

fn indent(
    text: &str,
    depth: usize,
) -> String {
    let prefix = "\t".repeat(depth);
    let mut indented = String::new();
    for (i, line) in text.lines().enumerate() {
        indented.push_str(&prefix);
        indented.push_str(line);
        if i < text.lines().count() - 1 {
            indented.push_str("\n");
        }
    }
    return indented;
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    return match chars.next() {
        | Some(first) => first.to_uppercase().chain(chars).collect(),
        | None => String::new(),
    };
}

fn transform_to_pascal_case(text: &str) -> String {
    return text.split_whitespace().map(capitalize).collect();
}

fn main() {
    let data_file_path = Path::new(
        &std::env::var("CARGO_MANIFEST_DIR")
            .expect("Cannot retrieve CARGO_MANIFEST_DIR environment variable."),
    )
    .join("../../data/data.json");

    // Generating the catalogue should only happen if the cards
    // database has been updated or if the build script has been modified.
    println!("cargo::rerun-if-changed={}", data_file_path.display());
    println!("cargo::rerun-if-changed=build.rs");

    let database_str = match fs::read_to_string(&data_file_path) {
        | Ok(content) => content,
        | Err(err) => {
            println!(
                "cargo::error=Could not read {}: {err}",
                data_file_path.display()
            );
            return;
        },
    };

    let catalogue: Catalogue = match serde_json::from_str(&database_str) {
        | Ok(cat) => cat,
        | Err(err) => {
            println!(
                "cargo::error={} is not a valid JSON: {err}",
                data_file_path.display()
            );
            return;
        },
    };

    let mut out_data = String::new();
    let mut out_types = String::new();

    let mut sorted_cards: Vec<&Card> = catalogue.cards.iter().collect();
    sorted_cards.sort_unstable_by(|a, b| return a.name.cmp(&b.name));

    let mut sorted_expansions: Vec<&Expansion> = catalogue.expansions.iter().collect();
    sorted_expansions.sort_unstable_by(|a, b| {
        let oldest_edition_a = a
            .editions
            .iter()
            .min_by_key(|edition| return edition.release_date)
            .unwrap();
        let oldest_edition_b = b
            .editions
            .iter()
            .min_by_key(|edition| return edition.release_date)
            .unwrap();
        return oldest_edition_a
            .release_date
            .cmp(&oldest_edition_b.release_date);
    });

    out_types.push_str("#[repr(u8)]\npub enum CardId {\n");
    for card in &sorted_cards {
        out_types.push_str(&format!("\t{},\n", card.name.replace(" ", "")));
    }
    out_types.push_str("}\n\n");

    let mut card_types: Vec<&String> = sorted_cards
        .iter()
        .flat_map(|card| return &card.types)
        .collect();
    card_types.sort_unstable();
    card_types.dedup();

    let mut nb_expansions = 0;
    out_types.push_str("#[repr(u8)]\npub enum ExpansionId {\n");
    for expansion in &sorted_expansions {
        for edition in &expansion.editions {
            let suffix = transform_to_pascal_case(&edition.name);
            out_types.push_str(&format!("\t{}{},\n", expansion.name, suffix));
            nb_expansions += 1;
        }
    }
    out_types.push_str("}\n\n");

    out_data.push_str(&format!(
        "const EXPANSIONS: [Expansion; {}] = [\n",
        nb_expansions
    ));
    for expansion in sorted_expansions {
        out_data.push_str(&format!("{},\n", indent(&expansion.to_src(), 1)));
    }
    out_data.push_str("];\n\n");

    out_data.push_str(&format!(
        "const CARDS: [Card; {}] = [\n",
        sorted_cards.len()
    ));
    for card in sorted_cards {
        out_data.push_str(&format!("{},\n", indent(&card.to_src(), 1)));
    }
    out_data.push_str("];\n");

    let output_dir =
        std::env::var("OUT_DIR").expect("Cannot retrieve OUT_DIR environment variable.");

    let output_data_file = Path::new(&output_dir).join("catalogue_data.rs");
    fs::write(&output_data_file, out_data).unwrap_or_else(|err| {
        println!(
            "cargo::error=Cannot write {}: {err}.",
            output_data_file.display()
        );
        return;
    });

    let output_types_file = Path::new(&output_dir).join("catalogue_types.rs");
    fs::write(&output_types_file, out_types).unwrap_or_else(|err| {
        println!(
            "cargo::error=Cannot write {}: {err}.",
            output_types_file.display()
        );
        return;
    });

    // println!("cargo::error={}", output_types_file.display());
}
