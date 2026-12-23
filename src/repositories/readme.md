# Persistencia SQLite

Ejecuta sentencias SQL parametrizadas y devuelve modelos/proyecciones.

## Módulos de rust-studio-booking-api

- [booking/](booking/readme.md)
- [mod.rs](mod.rs)
- [professional/](professional/readme.md)
- [service/](service/readme.md)
- [slot/](slot/readme.md)

## Regla de dependencia

No devolver respuestas Axum ni interpolar entradas del cliente en SQL. Preservar la atomicidad de operaciones sensibles a concurrencia.

[Mapa de código](../readme.md) · [Arquitectura](../../docs/ARCHITECTURE.md)
