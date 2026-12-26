# Cómo está hecho

Un solo programa en Rust. Levanta un servidor que solo se ve desde esta PC (`127.0.0.1:3118`), y la ventana es esa misma página abierta con Tauri. La página es HTML, CSS y JavaScript sin compilar y viaja adentro del `.exe`.

```mermaid
flowchart LR
  I[Impultienda] --> C[Tu Claude Code]
  M[Meta Ads] --> C
  C -->|respuestas en archivos| R[recolectar]
  R --> K[calcular]
  K --> B[(SQLite en tu PC)]
  B --> W[Panel]
  K -->|números resumidos| A[Consejos con Claude]
  A --> B
  K --> V[Avisos y Telegram]
  B -->|MCP, solo lectura| P[Tus preguntas en Claude Code]
```

## El recorrido de una actualización

1. `recolectar.rs` arma la lista exacta de consultas, todas de lectura, y se la pasa a Claude Code sin ventana (`claude -p`, modelo Haiku). Solo puede usar esas herramientas. Cada respuesta queda en un archivo y el programa la lee de ahí. Así un modelo nunca copia un número a mano. Lo que falte se vuelve a pedir.
2. `calcular.rs` cruza ventas y anuncios por el identificador del anuncio que viene en el UTM y saca totales, señales y horarios. `ganancia.rs` descuenta comisiones y gastos; `cambios.rs` compara 7 días antes y después de cada cambio.
3. `piezas.rs` baja las imágenes de los anuncios y agrupa los que son iguales.
4. `negocio.rs` guarda el resultado, pide los consejos si toca y dispara los avisos (`avisos.rs`).

## Archivos

| Archivo | Qué hace |
|---|---|
| `src/main.rs`, `src/ventana.rs` | Órdenes, ventana e ícono al lado del reloj |
| `src/servidor.rs`, `src/web.rs` | Las rutas y la página |
| `src/lugares.rs`, `src/ajustes.rs` | Carpetas, ajustes y conexiones |
| `src/ejemplo.rs` | El negocio inventado. Pasa por las mismas cuentas que uno real |
| `src/base.rs` | SQLite |
| `src/mcp.rs` | El MCP: las consultas que puede hacer Claude Code |
| `consejos/prompt.md` | Lo que se le pide a Claude para los consejos |
| `web/secciones.js`, `web/crecer.js` | Las pestañas |
| `web/globo.js`, `web/mapa.js` | El globo |

## Hacia dónde va

- [ ] Separar «traer», «traducir a un formato común» y «calcular», para sumar otras tiendas.
- [ ] Meta directo, con el token de cada uno, sin pasar por Claude. Más rápido y sin gastar plan.
- [ ] Impultienda directo, si la plataforma habilita una forma oficial.
- [ ] Hotmart, Tiendanube, Shopify.
- [ ] Elegir la zona horaria y la moneda.
- [ ] Mac y Linux.
