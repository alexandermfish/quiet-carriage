//! Authored route topology. Immutable snapshots keep in-progress legs stable.
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    path::Path,
};

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    pub name: String,
    pub real_city: String,
    pub station_assets: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssetSet {
    pub manifest: String,
    pub status: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub from: String,
    pub to: String,
    pub scenery_assets: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Universe {
    pub links: Vec<String>,
    pub default_leg: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Network {
    pub schema: u32,
    pub default_universe: u32,
    pub places: BTreeMap<String, Place>,
    pub asset_sets: BTreeMap<String, AssetSet>,
    pub links: BTreeMap<String, Link>,
    pub universes: BTreeMap<u32, Universe>,
}

/// An owned launch/leg snapshot; source-file edits cannot change it in flight.
#[derive(Clone, Debug)]
pub struct Leg {
    pub universe: u32,
    pub id: String,
    pub from_id: String,
    pub to_id: String,
    pub from: Place,
    pub to: Place,
    pub scenery_assets: AssetSet,
}

impl Network {
    pub fn parse(source: &str) -> Result<Self, String> {
        let map: Self =
            serde_json::from_str(source).map_err(|error| format!("route map: {error}"))?;
        map.validate()?;
        Ok(map)
    }

    pub fn builtin() -> Self {
        Self::parse(include_str!("../../assets/routes/map.json"))
            .expect("validated built-in route map")
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let source = std::fs::read_to_string(path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        Self::parse(&source)
    }

    fn validate(&self) -> Result<(), String> {
        if self.schema != 1 || !self.universes.contains_key(&self.default_universe) {
            return Err("route map: unsupported schema or missing default universe".into());
        }
        for (id, place) in &self.places {
            if place.name.trim().is_empty()
                || place.real_city.trim().is_empty()
                || !self.asset_sets.contains_key(&place.station_assets)
            {
                return Err(format!(
                    "route map: invalid place or station asset set: {id}"
                ));
            }
        }
        for (id, asset) in &self.asset_sets {
            let path = Path::new(&asset.manifest);
            if path.is_absolute()
                || path
                    .components()
                    .any(|part| matches!(part, std::path::Component::ParentDir))
                || asset.manifest.trim().is_empty()
                || asset.status.trim().is_empty()
            {
                return Err(format!("route map: invalid asset manifest/status: {id}"));
            }
        }
        for (id, link) in &self.links {
            if link.from == link.to
                || !self.places.contains_key(&link.from)
                || !self.places.contains_key(&link.to)
                || !self.asset_sets.contains_key(&link.scenery_assets)
            {
                return Err(format!(
                    "route map: invalid endpoints or scenery asset set: {id}"
                ));
            }
        }
        for (iteration, universe) in &self.universes {
            let unique: BTreeSet<_> = universe.links.iter().collect();
            if unique.len() != universe.links.len()
                || !universe.links.contains(&universe.default_leg)
                || universe.links.iter().any(|id| !self.links.contains_key(id))
            {
                return Err(format!(
                    "route map: invalid links/default leg in universe {iteration}"
                ));
            }
        }
        Ok(())
    }

    pub fn select(&self, iteration: Option<u32>, link_id: Option<&str>) -> Result<Leg, String> {
        let iteration = iteration.unwrap_or(self.default_universe);
        let universe = self
            .universes
            .get(&iteration)
            .ok_or_else(|| format!("unknown universe: {iteration}"))?;
        let id = link_id.unwrap_or(&universe.default_leg);
        if !universe.links.iter().any(|link| link == id) {
            return Err(format!("link {id} is unavailable in universe {iteration}"));
        }
        let link = &self.links[id];
        Ok(Leg {
            universe: iteration,
            id: id.into(),
            from_id: link.from.clone(),
            to_id: link.to.clone(),
            from: self.places[&link.from].clone(),
            to: self.places[&link.to].clone(),
            scenery_assets: self.asset_sets[&link.scenery_assets].clone(),
        })
    }

    /// Find a directed itinerary only through links available in this universe.
    pub fn path(&self, iteration: u32, from: &str, to: &str) -> Option<Vec<String>> {
        let universe = self.universes.get(&iteration)?;
        if !self.places.contains_key(from) || !self.places.contains_key(to) {
            return None;
        }
        let mut queue = VecDeque::from([from.to_owned()]);
        let mut visited = BTreeSet::from([from.to_owned()]);
        let mut previous = BTreeMap::new();
        while let Some(place) = queue.pop_front() {
            if place == to {
                let mut result = Vec::new();
                let mut cursor = to;
                while cursor != from {
                    let id: &String = previous.get(cursor)?;
                    result.push(id.clone());
                    cursor = &self.links[id].from;
                }
                result.reverse();
                return Some(result);
            }
            for id in &universe.links {
                let link = &self.links[id];
                if link.from == place && visited.insert(link.to.clone()) {
                    previous.insert(link.to.clone(), id.clone());
                    queue.push_back(link.to.clone());
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_later_universe_can_replace_the_direct_link_with_two_legs() {
        let mut value: serde_json::Value =
            serde_json::from_str(include_str!("../../assets/routes/map.json")).unwrap();
        value["places"]["new-city"] =
            json!({"name":"New City", "real_city":"lille", "station_assets":"lille-station"});
        value["links"]["london-new-city"] =
            json!({"from":"london", "to":"new-city", "scenery_assets":"london-lille-country"});
        value["links"]["new-city-lille"] =
            json!({"from":"new-city", "to":"lille", "scenery_assets":"london-lille-country"});
        value["universes"]["1"] =
            json!({"links":["london-new-city","new-city-lille"], "default_leg":"london-new-city"});
        let map = Network::parse(&value.to_string()).unwrap();
        assert_eq!(map.path(0, "london", "lille").unwrap(), ["london-lille"]);
        assert_eq!(
            map.path(1, "london", "lille").unwrap(),
            ["london-new-city", "new-city-lille"]
        );
        assert!(map.select(Some(1), Some("london-lille")).is_err());
        assert_eq!(map.select(Some(1), None).unwrap().to.name, "New City");
        assert!(map.path(1, "lille", "london").is_none());
    }

    #[test]
    fn names_and_real_city_mappings_are_data_and_selected_legs_are_snapshots() {
        let mut map = Network::builtin();
        let leg = map.select(None, None).unwrap();
        map.places.get_mut("lille").unwrap().name = "An authored name".into();
        map.places.get_mut("lille").unwrap().real_city = "another-profile".into();
        assert_eq!(leg.to.name, "Lille");
        assert_eq!(
            map.select(None, None).unwrap().to.real_city,
            "another-profile"
        );
        assert_eq!(map.select(None, None).unwrap().to.name, "An authored name");
    }

    #[test]
    fn bad_references_and_unknown_fields_fail_clearly() {
        let original: serde_json::Value =
            serde_json::from_str(include_str!("../../assets/routes/map.json")).unwrap();
        for (field, value) in [("to", "missing"), ("scenery_assets", "missing")] {
            let mut bad = original.clone();
            bad["links"]["london-lille"][field] = json!(value);
            assert!(Network::parse(&bad.to_string()).is_err());
        }
        let mut bad = original;
        bad["places"]["lille"]["real_citty"] = json!("typo");
        assert!(Network::parse(&bad.to_string()).is_err());
        assert!(Network::builtin().select(Some(999), None).is_err());
    }
}
