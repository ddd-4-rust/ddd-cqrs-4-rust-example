//! Person repository trait.
//!
//! 1:1 translation of `PersonRepository extends Repository<PersonId, Person>`.

use crate::domain::person::Person;
use crate::PersonId;
use async_trait::async_trait;
use ddd_4_rust_core::Repository;

/// Repository for Person aggregates.
#[async_trait]
pub trait PersonRepository: Repository<PersonId, Person> {}
