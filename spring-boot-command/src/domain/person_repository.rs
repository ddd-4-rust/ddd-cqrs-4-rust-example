//! Person repository trait.
//!
//! 1:1 translation of `PersonRepository extends Repository<PersonId, Person>`.

use async_trait::async_trait;
use cqrs4r_spring_example_shared::PersonId;
use ddd_4_rust_core::{AggregateError, AggregateRoot, Repository};
use crate::domain::person::Person;

/// Repository for Person aggregates.
#[async_trait]
pub trait PersonRepository: Repository<PersonId, Person> + Send + Sync {}
