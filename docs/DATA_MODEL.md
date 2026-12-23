# Modelo de datos de Studio Booking API

Servicios de 30/60/90 minutos, profesionales y reservas con inicio/fin UTC. La jornada es 09:00–18:00 UTC, a pasos de media hora, dentro de siete días calendario UTC incluyendo hoy.

Un trigger SQLite impide solapamientos del mismo profesional dentro del INSERT. Consultar slots no garantiza la reserva: el POST vuelve a validar y puede devolver conflicto.

## Fuentes de verdad

- [Migraciones](../migrations/readme.md): tablas, restricciones, índices y datos iniciales.
- [Modelos](../src/models/readme.md): entidades y proyecciones internas.
- [Interfaces](../src/interfaces/readme.md): entradas JSON/query.
- [Repositorios](../src/repositories/readme.md): SQL parametrizado y transacciones.
- [Vistas](../src/views/readme.md): forma de salida HTTP.

SQLite se abre con claves foráneas, journal WAL, pool máximo de cuatro conexiones y busy timeout de cinco segundos; ver [database.rs](../src/config/database.rs). Las migraciones se aplican antes de escuchar. Añade migraciones nuevas; no cambies archivos aplicados ni sus checksums.

El workspace es único: no existe separación por usuario. [OPERATIONS.md](OPERATIONS.md) describe cómo preservar la base sin copiar un archivo WAL activo de forma incompleta.
