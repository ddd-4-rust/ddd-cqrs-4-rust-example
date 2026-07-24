//! Actix query views (Java Quarkus query views).

pub mod person_list {
    pub use cqrs4r_example_core::PersonListView;
}

pub mod statistics {
    /// Marker for Java `StatisticView`.
    pub struct StatisticView;
}
