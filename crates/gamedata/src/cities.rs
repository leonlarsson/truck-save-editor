//! The installed game's cities, from its city definitions (`def/city.sii` and the `city.*.sii`
//! files each map DLC adds): every city's token, the text key of its proper name, its country,
//! and which have a truck dealer (`vehicle_brands[]`). And the countries (`def/country.sii` and
//! its includes): each one's short code as the game shows it after a city (`Verona (I)`).

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default)]
pub(crate) struct Cities {
    /// Token → the key of its name in the game's text (`berlin` → `berlin`).
    pub names: BTreeMap<String, String>,
    /// A name key → the name as the definition writes it (`aberdeen` → `Aberdeen`), for cities
    /// and countries (or states): the game's text has no entry for these keys in ATS, which
    /// doesn't translate place names.
    pub plain_names: BTreeMap<String, String>,
    /// Tokens of the cities with a truck dealer.
    pub dealers: BTreeSet<String>,
    /// City token → its country's token (`verona` → `italy`).
    pub countries: BTreeMap<String, String>,
    /// Country token → its short code (`italy` → `I`).
    pub country_codes: BTreeMap<String, String>,
    /// Country token → the key of its name in the game's text (`italy`).
    pub country_names: BTreeMap<String, String>,
}

/// Cities whose definition lists dealer brands but whose map has no dealer: the game doesn't count
/// a dealer there (checked against the 1.62 map's dealer prefabs, and a save's Career Progress:
/// 144 truck dealers, not 146).
const DEALERS_NOT_ON_MAP: [&str; 2] = ["edirne", "veli_tarnovo"];

impl Cities {
    /// Adds the cities a `city.sii` (or a DLC's `city.*.sii`) defines.
    pub(crate) fn add(&mut self, document: &sii::Document) {
        for unit in document.units_of_kind("city_data") {
            let Some(token) = unit.id.strip_prefix("city.") else {
                continue;
            };
            let name_key = unit
                .single("city_name_localized")
                .map(|key| sii::value::parse_string(key).trim_matches('@').to_string())
                .filter(|key| !key.is_empty())
                .unwrap_or_else(|| token.to_string());
            if let Some(name) = plain_name(unit, "city_name") {
                self.plain_names.insert(name_key.clone(), name);
            }
            self.names.insert(token.to_string(), name_key);
            if let Some(country) = unit.single("country") {
                // Tokens are lowercase, and the game reads them as such: Pécs' definition says
                // `Hungary` (as of 1.62), and without this it had no country, code or plates.
                let country = sii::value::parse_string(country).to_lowercase();
                if !country.is_empty() {
                    self.countries.insert(token.to_string(), country);
                }
            }
            if !unit.items("vehicle_brands").is_empty() && !DEALERS_NOT_ON_MAP.contains(&token) {
                self.dealers.insert(token.to_string());
            }
        }
    }

    /// Adds the countries a `country.sii` (or a DLC's `country.*.sii`) defines.
    pub(crate) fn add_countries(&mut self, document: &sii::Document) {
        for unit in document.units_of_kind("country_data") {
            let Some(token) = unit.id.strip_prefix("country.data.") else {
                continue;
            };
            let name_key = unit
                .single("name_localized")
                .map(|key| sii::value::parse_string(key).trim_matches('@').to_string())
                .filter(|key| !key.is_empty())
                .unwrap_or_else(|| token.to_string());
            if let Some(name) = plain_name(unit, "name") {
                self.plain_names.insert(name_key.clone(), name);
            }
            self.country_names.insert(token.to_string(), name_key);
            if let Some(code) = unit.single("country_code") {
                let code = sii::value::parse_string(code).to_string();
                if !code.is_empty() {
                    self.country_codes.insert(token.to_string(), code);
                }
            }
        }
    }
}

/// A definition's plain name (`city_name: "Aberdeen"`), if it has one.
fn plain_name(unit: &sii::Unit, field: &str) -> Option<String> {
    unit.single(field)
        .map(|name| sii::value::parse_string(name).to_string())
        .filter(|name| !name.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A city whose definition writes its country with a capital (as the game's Pécs does)
    /// still gets that country and its code.
    #[test]
    fn a_capitalised_country_token_is_read_as_the_game_reads_it() {
        let cities_text = "SiiNunit\n{\ncity_data : city.pecs\n{\n city_name: \"Pécs\"\n country: Hungary\n}\n}\n";
        let countries_text = "SiiNunit\n{\ncountry_data : country.data.hungary\n{\n name: \"Hungary\"\n country_code: \"H\"\n}\n}\n";
        let mut cities = Cities::default();
        cities.add(&sii::parse_text(cities_text).expect("the sample parses"));
        cities.add_countries(&sii::parse_text(countries_text).expect("the sample parses"));
        assert_eq!(
            cities.countries.get("pecs").map(String::as_str),
            Some("hungary")
        );
        assert_eq!(
            cities.country_codes.get("hungary").map(String::as_str),
            Some("H")
        );
    }
}
