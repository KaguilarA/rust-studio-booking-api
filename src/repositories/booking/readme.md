# Persistencia SQLite: booking

Módulo de `rust-studio-booking-api` en `src/repositories/booking`. Ejecuta sentencias SQL parametrizadas y devuelve modelos/proyecciones.

## Archivos y módulos

- [mod.rs](mod.rs)
- [repository.rs](repository.rs)

## Declaraciones del módulo

Inventario de nombres exportados; sus tipos y comportamiento se consultan en el archivo propietario.

| Archivo                        | Declaraciones                      |
| ------------------------------ | ---------------------------------- |
| [repository.rs](repository.rs) | `find`, `create`, `list`, `cancel` |

## Mantenimiento

No devolver respuestas Axum ni interpolar entradas del cliente en SQL. Preservar la atomicidad de operaciones sensibles a concurrencia.

Volver a [repositories](../readme.md) y consultar la [arquitectura](../../../docs/ARCHITECTURE.md).
