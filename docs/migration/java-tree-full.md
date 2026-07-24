# Java tree (ddd-cqrs-4-java-example)

> Snapshot: 2026-07-23T01:48Z

## spring-boot main
- spring-boot/command/src/main/java/org/fuin/cqrs4j/example/spring/command/app/CmdApplication.java
- spring-boot/command/src/main/java/org/fuin/cqrs4j/example/spring/command/controller/PersonController.java
- spring-boot/command/src/main/java/org/fuin/cqrs4j/example/spring/command/domain/CreatePersonCommand.java
- spring-boot/command/src/main/java/org/fuin/cqrs4j/example/spring/command/domain/DeletePersonCommand.java
- spring-boot/command/src/main/java/org/fuin/cqrs4j/example/spring/command/domain/DuplicatePersonNameException.java
- spring-boot/command/src/main/java/org/fuin/cqrs4j/example/spring/command/domain/EventStorePersonRepository.java
- spring-boot/command/src/main/java/org/fuin/cqrs4j/example/spring/command/domain/Person.java
- spring-boot/command/src/main/java/org/fuin/cqrs4j/example/spring/command/domain/PersonRepository.java
- spring-boot/query/src/main/java/org/fuin/cqrs4j/example/spring/query/app/QryApplication.java
- spring-boot/query/src/main/java/org/fuin/cqrs4j/example/spring/query/app/QryBeanConfig.java
- spring-boot/query/src/main/java/org/fuin/cqrs4j/example/spring/query/views/personlist/Person.java
- spring-boot/query/src/main/java/org/fuin/cqrs4j/example/spring/query/views/personlist/PersonCreatedEventHandler.java
- spring-boot/query/src/main/java/org/fuin/cqrs4j/example/spring/query/views/personlist/PersonDeletedEventHandler.java
- spring-boot/query/src/main/java/org/fuin/cqrs4j/example/spring/query/views/personlist/PersonListController.java
- spring-boot/query/src/main/java/org/fuin/cqrs4j/example/spring/query/views/personlist/PersonListEntry.java
- spring-boot/query/src/main/java/org/fuin/cqrs4j/example/spring/query/views/personlist/PersonListView.java
- spring-boot/query/src/main/java/org/fuin/cqrs4j/example/spring/query/views/statistics/EntityType.java
- spring-boot/query/src/main/java/org/fuin/cqrs4j/example/spring/query/views/statistics/QryStatisticController.java
- spring-boot/query/src/main/java/org/fuin/cqrs4j/example/spring/query/views/statistics/Statistic.java
- spring-boot/query/src/main/java/org/fuin/cqrs4j/example/spring/query/views/statistics/StatisticEntity.java
- spring-boot/query/src/main/java/org/fuin/cqrs4j/example/spring/query/views/statistics/StatisticView.java
- spring-boot/shared/src/main/java/org/fuin/cqrs4j/example/spring/shared/Config.java
- spring-boot/shared/src/main/java/org/fuin/cqrs4j/example/spring/shared/GlobalExceptionHandler.java
- spring-boot/shared/src/main/java/org/fuin/cqrs4j/example/spring/shared/PersonCreatedEvent.java
- spring-boot/shared/src/main/java/org/fuin/cqrs4j/example/spring/shared/PersonDeletedEvent.java
- spring-boot/shared/src/main/java/org/fuin/cqrs4j/example/spring/shared/PersonId.java
- spring-boot/shared/src/main/java/org/fuin/cqrs4j/example/spring/shared/PersonName.java
- spring-boot/shared/src/main/java/org/fuin/cqrs4j/example/spring/shared/SharedConfig.java
- spring-boot/shared/src/main/java/org/fuin/cqrs4j/example/spring/shared/SharedJacksonModule.java

## spring-boot test
- spring-boot/command/src/test/java/org/fuin/cqrs4j/example/spring/command/api/PersonControllerIT.java
- spring-boot/command/src/test/java/org/fuin/cqrs4j/example/spring/command/domain/CreatePersonCommandTest.java
- spring-boot/command/src/test/java/org/fuin/cqrs4j/example/spring/command/domain/DeletePersonCommandTest.java
- spring-boot/command/src/test/java/org/fuin/cqrs4j/example/spring/command/domain/PersonTest.java
- spring-boot/query/src/test/java/org/fuin/cqrs4j/example/spring/query/views/personlist/PersonListControllerIT.java
- spring-boot/shared/src/test/java/org/fuin/cqrs4j/example/spring/shared/ArchitectureTest.java
- spring-boot/shared/src/test/java/org/fuin/cqrs4j/example/spring/shared/PersonCreatedEventTest.java
- spring-boot/shared/src/test/java/org/fuin/cqrs4j/example/spring/shared/PersonDeletedEventTest.java
- spring-boot/shared/src/test/java/org/fuin/cqrs4j/example/spring/shared/PersonIdTest.java
- spring-boot/shared/src/test/java/org/fuin/cqrs4j/example/spring/shared/PersonNameTest.java

## quarkus main (optional / deferred)
- quarkus/command/src/main/java/org/fuin/cqrs4j/example/quarkus/command/api/AggregateAlreadyExistsExceptionMapper.java
- quarkus/command/src/main/java/org/fuin/cqrs4j/example/quarkus/command/api/AggregateDeletedExceptionMapper.java
- quarkus/command/src/main/java/org/fuin/cqrs4j/example/quarkus/command/api/AggregateNotFoundExceptionMapper.java
- quarkus/command/src/main/java/org/fuin/cqrs4j/example/quarkus/command/api/AggregateVersionConflictExceptionMapper.java
- quarkus/command/src/main/java/org/fuin/cqrs4j/example/quarkus/command/api/AggregateVersionNotFoundExceptionMapper.java
- quarkus/command/src/main/java/org/fuin/cqrs4j/example/quarkus/command/api/CommandExecutionFailedExceptionMapper.java
- quarkus/command/src/main/java/org/fuin/cqrs4j/example/quarkus/command/api/ConstraintViolationExceptionMapper.java
- quarkus/command/src/main/java/org/fuin/cqrs4j/example/quarkus/command/api/PersonResource.java
- quarkus/command/src/main/java/org/fuin/cqrs4j/example/quarkus/command/app/CmdApp.java
- quarkus/command/src/main/java/org/fuin/cqrs4j/example/quarkus/command/domain/DuplicatePersonNameException.java
- quarkus/command/src/main/java/org/fuin/cqrs4j/example/quarkus/command/domain/EventStorePersonRepository.java
- quarkus/command/src/main/java/org/fuin/cqrs4j/example/quarkus/command/domain/Person.java
- quarkus/command/src/main/java/org/fuin/cqrs4j/example/quarkus/command/domain/PersonRepository.java
- quarkus/command/src/main/java/org/fuin/cqrs4j/example/quarkus/command/domain/PersonRepositoryFactory.java
- quarkus/query/src/main/java/org/fuin/cqrs4j/example/quarkus/query/app/QryApp.java
- quarkus/query/src/main/java/org/fuin/cqrs4j/example/quarkus/query/app/QryCheckForViewUpdatesEvent.java
- quarkus/query/src/main/java/org/fuin/cqrs4j/example/quarkus/query/app/QryScheduler.java
- quarkus/query/src/main/java/org/fuin/cqrs4j/example/quarkus/query/views/common/QryProjectionPosition.java
- quarkus/query/src/main/java/org/fuin/cqrs4j/example/quarkus/query/views/common/QryProjectionPositionRepository.java
- quarkus/query/src/main/java/org/fuin/cqrs4j/example/quarkus/query/views/common/QuarkusViewManager.java
- quarkus/query/src/main/java/org/fuin/cqrs4j/example/quarkus/query/views/personlist/PersonCreatedEventHandler.java
- quarkus/query/src/main/java/org/fuin/cqrs4j/example/quarkus/query/views/personlist/PersonDeletedEventHandler.java
- quarkus/query/src/main/java/org/fuin/cqrs4j/example/quarkus/query/views/personlist/PersonListEntry.java
- quarkus/query/src/main/java/org/fuin/cqrs4j/example/quarkus/query/views/personlist/PersonListEventChunkHandler.java
- quarkus/query/src/main/java/org/fuin/cqrs4j/example/quarkus/query/views/personlist/PersonListEventDispatcher.java
- quarkus/query/src/main/java/org/fuin/cqrs4j/example/quarkus/query/views/personlist/PersonListProjector.java
- quarkus/query/src/main/java/org/fuin/cqrs4j/example/quarkus/query/views/personlist/PersonListResource.java
- quarkus/query/src/main/java/org/fuin/cqrs4j/example/quarkus/query/views/statistic/EntityType.java
- quarkus/query/src/main/java/org/fuin/cqrs4j/example/quarkus/query/views/statistic/QryStatisticResource.java
- quarkus/query/src/main/java/org/fuin/cqrs4j/example/quarkus/query/views/statistic/Statistic.java
- quarkus/query/src/main/java/org/fuin/cqrs4j/example/quarkus/query/views/statistic/StatisticEntity.java
- quarkus/query/src/main/java/org/fuin/cqrs4j/example/quarkus/query/views/statistic/StatisticView.java
- quarkus/shared/src/main/java/org/fuin/cqrs4j/example/quarkus/shared/Config.java
- quarkus/shared/src/main/java/org/fuin/cqrs4j/example/quarkus/shared/CreatePersonCommand.java
- quarkus/shared/src/main/java/org/fuin/cqrs4j/example/quarkus/shared/DeletePersonCommand.java
- quarkus/shared/src/main/java/org/fuin/cqrs4j/example/quarkus/shared/EventStoreFactory.java
- quarkus/shared/src/main/java/org/fuin/cqrs4j/example/quarkus/shared/HttpClientFactory.java
- quarkus/shared/src/main/java/org/fuin/cqrs4j/example/quarkus/shared/JsonbFactory.java
- quarkus/shared/src/main/java/org/fuin/cqrs4j/example/quarkus/shared/PersonCreatedEvent.java
- quarkus/shared/src/main/java/org/fuin/cqrs4j/example/quarkus/shared/PersonDeletedEvent.java
- quarkus/shared/src/main/java/org/fuin/cqrs4j/example/quarkus/shared/PersonId.java
- quarkus/shared/src/main/java/org/fuin/cqrs4j/example/quarkus/shared/PersonName.java
- quarkus/shared/src/main/java/org/fuin/cqrs4j/example/quarkus/shared/ProjectionAdminEventStoreFactory.java
- quarkus/shared/src/main/java/org/fuin/cqrs4j/example/quarkus/shared/SerDeserializerRegistryFactory.java
- quarkus/shared/src/main/java/org/fuin/cqrs4j/example/quarkus/shared/SharedUtils.java

## demo / infra
- demo/create-harry-osborn-command.json
- demo/create-mary-jane-watson-command.json
- demo/create-persons.sh
- demo/create-peter-parker-command.json
- demo/delete-harry-osborn-command.json
- demo/delete-harry-osborn.sh
- docker-compose.yml
