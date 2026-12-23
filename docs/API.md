# Contrato HTTP de Studio Booking API

La especificación versionada es [openapi.json](../openapi.json); también se sirve en `GET /openapi.json`. Los ejemplos para REST Client están en [requests.http](../requests.http). Los controladores y pruebas son la referencia del comportamiento ejecutado; una discrepancia debe corregirse junto con el contrato.

## Operaciones declaradas

| Método y ruta           | Parámetros declarados                                                     | Respuestas declaradas                                  |
| ----------------------- | ------------------------------------------------------------------------- | ------------------------------------------------------ |
| `GET /health`           | —                                                                         | `200`                                                  |
| `GET /openapi.json`     | —                                                                         | `200`                                                  |
| `GET /services`         | —                                                                         | `200`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |
| `GET /professionals`    | —                                                                         | `200`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |
| `GET /slots`            | `date` (requerido), `serviceId` (requerido), `professionalId` (requerido) | `200`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |
| `GET /bookings`         | `date`, `professionalId`, `limit`, `offset`                               | `200`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |
| `POST /bookings`        | —                                                                         | `201`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |
| `GET /bookings/{id}`    | `id` (requerido)                                                          | `200`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |
| `DELETE /bookings/{id}` | `id` (requerido)                                                          | `204`, `400`, `404`, `409`, `413`, `415`, `422`, `500` |

Los cuerpos y schemas completos se encuentran en OpenAPI. La tabla enumera respuestas declaradas, no todos los fallos posibles de infraestructura.

## Errores y frontera HTTP

El formato común es `{"error":{"code":"...","message":"..."}}`. Los extractores JSON/query convierten sus errores a ese formato. El cuerpo JSON está limitado a 32 KiB. Consulta [middlewares](../src/middlewares/readme.md), [ApiError](../src/errors/api_error.rs) y las pruebas de transporte.

Esta demo no incluye autenticación ni autorización por usuario. No atribuyas a CORS un control de acceso para clientes que no sean navegador.

## Integración móvil

Un trigger SQLite impide solapamientos del mismo profesional dentro del INSERT. Consultar slots no garantiza la reserva: el POST vuelve a validar y puede devolver conflicto.

[Guía de integración](INTEGRATION.md) · [Datos](DATA_MODEL.md)
