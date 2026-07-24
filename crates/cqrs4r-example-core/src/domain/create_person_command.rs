//! Create person command.
//!
//! 1:1 translation of `CreatePersonCommand extends AbstractAggregateCommand<PersonId, PersonId>`.
//!
//! Wire JSON matches Java demo (kebab-case; no `event-type` field).

use crate::{PersonId, PersonName};
use chrono::{DateTime, Utc};
use cqrs_4_rust_core::{AggregateCommand, Command};
use ddd_4_rust_core::{
    AggregateVersion, DomainEvent, EntityId, EntityIdPath, Event, EventId, EventType,
};
use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::sync::Arc;

/// Command to create a new person.
#[derive(Debug, Clone)]
pub struct CreatePersonCommand {
    event_id: EventId,
    event_timestamp: DateTime<Utc>,
    entity_id_path: EntityIdPath,
    person_id: PersonId,
    name: PersonName,
}

impl CreatePersonCommand {
    /// Command type constant.
    pub const CMD_TYPE: &str = "CreatePersonCommand";

    /// Creates a create-person command.
    pub fn new(person_id: PersonId, name: PersonName) -> Self {
        let entity_id_path =
            EntityIdPath::new(vec![Arc::new(person_id) as Arc<dyn EntityId>]).expect("non-empty");
        Self {
            event_id: EventId::new(),
            event_timestamp: Utc::now(),
            entity_id_path,
            person_id,
            name,
        }
    }

    /// Returns the person name.
    pub fn name(&self) -> &PersonName {
        &self.name
    }

    /// Returns the aggregate root id.
    pub fn person_id(&self) -> PersonId {
        self.person_id
    }

    /// Validates required fields (demo / Bean Validation equivalent).
    pub fn validate(&self) -> Result<(), String> {
        if self.name.as_str().is_empty() {
            return Err("name must not be empty".into());
        }
        Ok(())
    }
}

impl Serialize for CreatePersonCommand {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(Some(4))?;
        map.serialize_entry("event-id", &self.event_id)?;
        map.serialize_entry("event-timestamp", &self.event_timestamp)?;
        map.serialize_entry("entity-id-path", &self.entity_id_path.as_base_type())?;
        map.serialize_entry("name", &self.name)?;
        map.end()
    }
}

impl<'de> Deserialize<'de> for CreatePersonCommand {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CmdVisitor;

        impl<'de> Visitor<'de> for CmdVisitor {
            type Value = CreatePersonCommand;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("CreatePersonCommand JSON")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'de>,
            {
                let mut event_id = None;
                let mut event_timestamp = None;
                let mut entity_id_path = None;
                let mut name = None;

                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "event-id" => event_id = Some(map.next_value()?),
                        "event-timestamp" => {
                            let raw: String = map.next_value()?;
                            event_timestamp = Some(parse_zoned_timestamp(&raw).map_err(de::Error::custom)?);
                        }
                        "entity-id-path" => {
                            let raw: String = map.next_value()?;
                            entity_id_path = Some(raw);
                        }
                        "name" => name = Some(map.next_value()?),
                        "event-type" | "aggregate-version" | "correlation-id" | "causation-id" => {
                            let _: serde_json::Value = map.next_value()?;
                        }
                        _ => {
                            let _: serde_json::Value = map.next_value()?;
                        }
                    }
                }

                let path_str = entity_id_path.ok_or_else(|| de::Error::missing_field("entity-id-path"))?;
                let person_id = PersonId::from_typed_string(&path_str)
                    .ok_or_else(|| de::Error::custom(format!("invalid entity-id-path: {path_str}")))?;
                let entity_id_path =
                    EntityIdPath::new(vec![Arc::new(person_id) as Arc<dyn EntityId>])
                        .map_err(de::Error::custom)?;

                Ok(CreatePersonCommand {
                    event_id: event_id.unwrap_or_else(EventId::new),
                    event_timestamp: event_timestamp.unwrap_or_else(Utc::now),
                    entity_id_path,
                    person_id,
                    name: name.ok_or_else(|| de::Error::missing_field("name"))?,
                })
            }
        }

        deserializer.deserialize_map(CmdVisitor)
    }
}

/// Parses Java `ZonedDateTime` string or RFC3339 into UTC.
pub(crate) fn parse_zoned_timestamp(raw: &str) -> Result<DateTime<Utc>, String> {
    // Strip `[Europe/Berlin]` suffix if present
    let cleaned = raw
        .split('[')
        .next()
        .unwrap_or(raw)
        .trim();
    if let Ok(dt) = DateTime::parse_from_rfc3339(cleaned) {
        return Ok(dt.with_timezone(&Utc));
    }
    // Try without colon in offset variants already covered by rfc3339
    chrono::NaiveDateTime::parse_from_str(cleaned, "%Y-%m-%dT%H:%M:%S%.f")
        .or_else(|_| chrono::NaiveDateTime::parse_from_str(cleaned, "%Y-%m-%dT%H:%M:%S"))
        .map(|n| n.and_utc())
        .map_err(|e| format!("invalid event-timestamp '{raw}': {e}"))
}

impl Event for CreatePersonCommand {
    fn event_id(&self) -> &EventId {
        &self.event_id
    }

    fn event_type(&self) -> &EventType {
        static TYPE: std::sync::OnceLock<EventType> = std::sync::OnceLock::new();
        TYPE.get_or_init(|| EventType::new(CreatePersonCommand::CMD_TYPE).expect("valid"))
    }

    fn event_timestamp(&self) -> &DateTime<Utc> {
        &self.event_timestamp
    }

    fn correlation_id(&self) -> Option<&EventId> {
        None
    }

    fn causation_id(&self) -> Option<&EventId> {
        None
    }
}

impl Command for CreatePersonCommand {}

impl DomainEvent<dyn EntityId> for CreatePersonCommand {
    fn entity_id_path(&self) -> &EntityIdPath {
        &self.entity_id_path
    }

    fn entity_id(&self) -> &dyn EntityId {
        &self.person_id
    }

    fn aggregate_version(&self) -> Option<&AggregateVersion> {
        None
    }
}

impl AggregateCommand<PersonId, dyn EntityId> for CreatePersonCommand {
    fn aggregate_root_id(&self) -> &PersonId {
        &self.person_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_demo_json() {
        let json = r#"{
            "event-id": "109a77b2-1de2-46fc-aee1-97fa7740a552",
            "event-timestamp": "2019-11-17T10:27:13.183+01:00[Europe/Berlin]",
            "entity-id-path": "PERSON 84565d62-115e-4502-b7c9-38ad69c64b05",
            "name": "Peter Parker"
        }"#;
        let cmd: CreatePersonCommand = serde_json::from_str(json).unwrap();
        assert_eq!(cmd.name().as_str(), "Peter Parker");
        assert_eq!(
            cmd.person_id().to_string(),
            "84565d62-115e-4502-b7c9-38ad69c64b05"
        );
    }
}
