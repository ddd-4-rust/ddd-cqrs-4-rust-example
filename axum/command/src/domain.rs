//! Domain model: Person aggregate, repository, commands.
//!
//! 1:1 translation of `org.fuin.cqrs4j.example.spring.command.domain`.

pub mod person;
pub mod person_repository;
pub mod event_store_person_repository;
pub mod create_person_command;
pub mod delete_person_command;
pub mod duplicate_person_name_exception;
