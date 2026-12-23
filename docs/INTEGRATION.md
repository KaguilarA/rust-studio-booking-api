# Integración con React Native

La app [rn-studio-booking](https://github.com/KaguilarA/rn-studio-booking) y esta API son repositorios independientes. La app actual no está conectada automáticamente al backend. Punto de entrada móvil: [src/hooks/booking/use-booking-screen.ts](https://github.com/KaguilarA/rn-studio-booking/blob/main/src/hooks/booking/use-booking-screen.ts).

## Adaptación necesaria

Un trigger SQLite impide solapamientos del mismo profesional dentro del INSERT. Consultar slots no garantiza la reserva: el POST vuelve a validar y puede devolver conflicto.

Crea un adaptador HTTP en src/api/ del frontend y coordina mutaciones desde hooks. No pongas SQL ni llamadas de servidor en componentes; define carga, error y la fuente autoritativa de datos.

## Red de desarrollo

| Cliente                   | Dirección de ejemplo               |
| ------------------------- | ---------------------------------- |
| Web en el mismo equipo    | `http://127.0.0.1:3103`            |
| Android Emulator habitual | `http://10.0.2.2:3103`             |
| Teléfono físico           | IP LAN del ordenador y puerto 3103 |

Para teléfono, el proceso debe escuchar en una interfaz alcanzable y el firewall permitir el puerto. BIND_ADDRESS controla esa escucha; CORS_ORIGIN debe coincidir con el origen web exacto. Estas opciones no crean autenticación. No guardes secretos en variables públicas de Expo.

[Contrato HTTP](API.md) · [Seguridad](../SECURITY.md)
