//! Delete person command.
//!
//! 1:1 translation of `DeletePersonCommand`.

use crate::domain::create_person_command::parse_zoned_timestamp;
use crate::PersonId;
use chrono::{DateTime, Utc};
use cqrs_4_rust_core::{AggregateCommand, Command};
use ddd_4_rust_core::{
    AggregateVersion, DomainEvent, EntityId, EntityIdPath, Event, EventId, EventType,
};
use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::sync::Arc;

/// Command to delete a person.
#[derive(Debug, Clone)]
pub struct DeletePersonCommand {
    event_id: EventId,
    event_timestamp: DateTime<Utc>,
    entity_id_path: EntityIdPath,
    person_id: PersonId,
    aggregate_version: Option<AggregateVersion>,
}

impl DeletePersonCommand {
    /// Command type constant.
    pub const CMD_TYPE: &str = "DeletePersonCommand";

    /// Creates a delete-person command.
    pub fn new(person_id: PersonId, aggregate_version: Option<AggregateVersion>) -> Self {
        let entity_id_path =
            EntityIdPath::new(vec![Arc::new(person_id) as Arc<dyn EntityId>]).expect("non-empty");
        Self {
            event_id: EventId::new(),
            event_timestamp: Utc::now(),
            entity_id_path,
            person_id,
            aggregate_version,
        }
    }

    /// Returns the aggregate root id.
    pub fn person_id(&self) -> PersonId {
        self.person_id
    }

    /// Returns the expected aggregate version as integer.
    pub fn aggregate_version_integer(&self) -> Option<u32> {
        self.aggregate_version
            .as_ref()
            .map(AggregateVersion::as_u32)
    }

    /// Validates required fields.
    pub fn validate(&self) -> Result<(), String> {
        if self.aggregate_version.is_none() {
            return Err("aggregate-version must not be null".into());
        }
        Ok(())
    }
}

impl Serialize for DeletePersonCommand {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(Some(5))?;
        map.serialize_entry("event-id", &self.event_id)?;
        map.serialize_entry("event-timestamp", &self.event_timestamp)?;
        map.serialize_entry("entity-id-path", &self.entity_id_path.as_base_type())?;
        if let Some(v) = &self.aggregate_version {
            map.serialize_entry("aggregate-version", &v.as_u32())?;
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for DeletePersonCommand {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CmdVisitor;

        impl<'de> Visitor<'de> for CmdVisitor {
            type Value = DeletePersonCommand;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("DeletePersonCommand JSON")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'de>,
            {
                let mut event_id = None;
                let mut event_timestamp = None;
                let mut entity_id_path = None;
                let mut aggregate_version = None;
                let mut name_ignored = false;

                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "event-id" => event_id = Some(map.next_value()?),
                        "event-timestamp" => {
                            let raw: String = map.next_value()?;
                            event_timestamp =
                                Some(parse_zoned_timestamp(&raw).map_err(de::Error::custom)?);
                        }
                        "entity-id-path" => {
                            let raw: String = map.next_value()?;
                            entity_id_path = Some(raw);
                        }
                        "aggregate-version" => {
                            let v: u32 = map.next_value()?;
                            aggregate_version = Some(AggregateVersion::new(v));
                        }
                        "name" => {
                            let _: String = map.next_value()?;
                            name_ignored = true;
                        }
                        _ => {
                            let _: serde_json::Value = map.next_value()?;
                        }
                    }
                }
                let _ = name_ignored;

                let path_str =
                    entity_id_path.ok_or_else(|| de::Error::missing_field("entity-id-path"))?;
                let person_id = PersonId::from_typed_string(&path_str)
                    .ok_or_else(|| de::Error::custom(format!("invalid entity-id-path: {path_str}")))?;
                let entity_id_path =
                    EntityIdPath::new(vec![Arc::new(person_id) as Arc<dyn EntityId>])
                        .map_err(de::Error::custom)?;

                Ok(DeletePersonCommand {
                    event_id: event_id.unwrap_or_else(EventId::new),
                    event_timestamp: event_timestamp.unwrap_or_else(Utc::now),
                    entity_id_path,
                    person_id,
                    aggregate_version,
                })
            }
        }

        deserializer.deserialize_map(CmdVisitor)
    }
}

impl Event for DeletePersonCommand {
    fn event_id(&self) -> &EventId {
        &self.event_id
    }

    fn event_type(&self) -> &EventType {
        static TYPE: std::sync::OnceLock<EventType> = std::sync::OnceLock::new();
        TYPE.get_or_init(|| EventType::new(DeletePersonCommand::CMD_TYPE).expect("valid"))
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

impl Command for DeletePersonCommand {}

impl DomainEvent<dyn EntityId> for DeletePersonCommand {
    fn entity_id_path(&self) -> &EntityIdPath {
        &self.entity_id_path
    }

    fn entity_id(&self) -> &dyn EntityId {
        &self.person_id
    }

    fn aggregate_version(&self) -> Option<&AggregateVersion> {
        self.aggregate_version.as_ref()
    }
}

impl AggregateCommand<PersonId, dyn EntityId> for DeletePersonCommand {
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
            "entity-id-path": "PERSON 954177c4-aeb7-4d1e-b6d7-3e02fe9432cb",
            "aggregate-version": 0,
            "name": "Harry Osborn"
        }"#;
        let cmd: DeletePersonCommand = serde_json::from_str(json).unwrap();
        assert_eq!(cmd.aggregate_version_integer(), Some(0));
        assert_eq!(
            cmd.person_id().to_string(),
            "954177c4-aeb7-4d1e-b6d7-3e02fe9432cb"
        );
    }
}
