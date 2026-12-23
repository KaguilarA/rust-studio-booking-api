# Pruebas de rust-studio-booking-api

Ejecuta cargo test --locked. Las pruebas HTTP usan el Router real y SQLite temporal; transport.rs comprueba salud, OpenAPI, CORS y rechazos de JSON con ServiceExt::oneshot.

## [api.rs](api.rs)

- reserves_blocks_overlap_allows_adjacency_and_independent_resources
- availability_and_cancellation
- rejects_past_off_grid_unknown_resources_and_outside_horizon
- concurrent_requests_across_two_pools_cannot_double_book
- bookings_survive_reopening_and_normalize_offsets

## [transport.rs](transport.rs)

- health_openapi_and_cors
- json_rejection_and_body_limits

Los tests unitarios internos también viven en los módulos de src. Las pruebas usan bases desechables y no deben apuntar a data/app.db de una sesión personal.

[Guía de pruebas](../docs/TESTING.md) · [Evidencia registrada](../docs/VALIDATION.md)
