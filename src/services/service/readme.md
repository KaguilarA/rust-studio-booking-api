# Casos de uso: service

Módulo de `rust-studio-booking-api` en `src/services/service`. Coordina validación y repositorios. validation.rs y otros módulos auxiliares contienen reglas cuando el recurso las necesita.

## Archivos y módulos

- [mod.rs](mod.rs)
- [operations.rs](operations.rs)

## Declaraciones del módulo

Inventario de nombres exportados; sus tipos y comportamiento se consultan en el archivo propietario.

| Archivo                        | Declaraciones     |
| ------------------------------ | ----------------- |
| [operations.rs](operations.rs) | `list`, `require` |

## Mantenimiento

Mantener Result y errores explícitos; preservar reglas y contratos antes de ampliar comportamiento.

Volver a [services](../readme.md) y consultar la [arquitectura](../../../docs/ARCHITECTURE.md).
