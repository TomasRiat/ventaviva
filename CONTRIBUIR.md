# Cómo contribuir

Hace falta Windows 10 u 11, [Rust](https://rustup.rs) 1.89 o más nuevo y las [herramientas de C++ de Visual Studio](https://visualstudio.microsoft.com/es/visual-cpp-build-tools/). Node solo se usa para armar el instalador.

## Probar sin cuentas

```
cargo run -- --servidor --ejemplo
```

Abre el panel con un negocio inventado en http://localhost:3118. No llama a Claude ni a ningún servicio.

Para editar la página sin recompilar, decile de dónde leerla (en PowerShell):

```
$env:VENTAVIVA_WEB = "$PWD\web"; cargo run -- --servidor --ejemplo
```

| Variable | Para qué |
|---|---|
| `VENTAVIVA_DATOS` | Otra carpeta de datos, así no tocás los tuyos |
| `VENTAVIVA_PUERTO` | Otro puerto en vez de 3118 |
| `VENTAVIVA_WEB` | Carpeta de la página, para editarla en vivo |
| `VENTAVIVA_CLAUDE` | Ruta de Claude Code, si no lo encuentra |

## Antes de mandar un cambio

```
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

- **Nunca subas datos reales**: ni nombres de tiendas, ni montos, ni números de cuenta, ni capturas de tu panel. Para mostrar algo, usá el ejemplo.
- Solo lectura: la app no cambia nada en Meta ni en Impultienda. Una prueba vigila que ninguna consulta escriba.
- Los textos de la app van en español rioplatense, cortos y sin jerga.
- Si cambiás una cuenta, sumá una prueba.

## Instalador

```
npx @tauri-apps/cli@2 build
```

Queda en `target/release/bundle/nsis/`.
