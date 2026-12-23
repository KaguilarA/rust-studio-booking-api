# Casos de uso: booking

Módulo de `rust-studio-booking-api` en `src/services/booking`. Coordina validación y repositorios. validation.rs y otros módulos auxiliares contienen reglas cuando el recurso las necesita.

## Archivos y módulos

- [filter.rs](filter.rs)
- [mod.rs](mod.rs)
- [service.rs](service.rs)
- [validation.rs](validation.rs)

## Declaraciones del módulo

Inventario de nombres exportados; sus tipos y comportamiento se consultan en el archivo propietario.

| Archivo                        | Declaraciones                          |
| ------------------------------ | -------------------------------------- |
| [filter.rs](filter.rs)         | `date_range`, `validate_pagination`    |
| [service.rs](service.rs)       | `create`, `find`, `cancel`, `list`     |
| [validation.rs](validation.rs) | `validate`, `validate_day`, `overlaps` |

## Mantenimiento

Mantener Result y errores explícitos; preservar reglas y contratos antes de ampliar comportamiento.

Volver a [services](../readme.md) y consultar la [arquitectura](../../../docs/ARCHITECTURE.md).
