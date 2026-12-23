# Mapa de código: rust-studio-booking-api

main.rs arranca el servidor. El Router conecta rutas, controladores, servicios y repositorios; las vistas presentan JSON a partir de modelos.

## Capas

- [api/](api/readme.md)
- [config/](config/readme.md)
- [controllers/](controllers/readme.md)
- [db/](db/readme.md)
- [errors/](errors/readme.md)
- [interfaces/](interfaces/readme.md)
- [lib.rs](lib.rs)
- [main.rs](main.rs)
- [middlewares/](middlewares/readme.md)
- [models/](models/readme.md)
- [repositories/](repositories/readme.md)
- [routes/](routes/readme.md)
- [services/](services/readme.md)
- [views/](views/readme.md)

## Cómo seguir una operación

Empieza en routes/booking/routes.rs, sigue controllers/booking/controller.rs y services/booking. Revisa repositories/booking para el acceso a SQLite y views/booking para la respuesta.

[Índice documental](../docs/README.md) · [Reglas del propietario](../AGENTS.md)
