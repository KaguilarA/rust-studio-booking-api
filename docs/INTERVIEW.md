# Entrevista: Studio Booking API

Muestra un flujo completo con requests.http y después sigue routes → domain → repository.

## ¿Por qué no comprobar disponibilidad y después insertar?

Otro cliente puede reservar entre esas dos operaciones. El trigger comprueba conflictos dentro de la escritura atómica de SQLite y responde 409 al perdedor.

## ¿Cómo verificas concurrencia?

La prueba abre dos pools independientes sobre el mismo archivo y hace POST en paralelo con tokio::join!. Exige un 201, un 409 y una sola reserva persistida.

## ¿Cómo calculas solapamientos?

start < existing_end && end > existing_start, para el mismo profesional. Esto permite que una cita empiece exactamente cuando termina otra.

## ¿Cómo pruebas el tiempo?

AppState almacena un fn() -> DateTime<Utc>. Producción usa Utc::now y tests un instante fijo.

## ¿Qué cambiaría en un negocio real?

Zona horaria de la sucursal, calendarios, identidad, políticas de cancelación y auditoría. En PostgreSQL usaría una restricción de exclusión para rangos o una transacción apropiada.

## ¿Dónde se ve Rust?

DTOs con derives de Serde, tipos explícitos, ownership al consumir y validar entradas, referencias prestadas al pool, Result con conversión From, handlers async sobre Tokio y estado clonable. Los tests ejecutan el Router sin abrir un puerto.
