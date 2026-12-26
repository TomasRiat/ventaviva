<p align="center"><img src="iconos/icono.png" width="96" alt=""></p>
<h1 align="center">Ventaviva</h1>
<p align="center">Cuánto vendiste de verdad, cuánto gastaste en anuncios y qué conviene tocar.<br>Un programa para Windows que corre en tu PC.<br><a href="https://tomasriat.github.io/ventaviva/">Conocelo en la web</a></p>

![Resumen con un negocio de ejemplo](documentos/capturas/resumen.png)

Si vendés productos digitales con [Impultienda](https://impultienda.ar) y hacés anuncios en Meta, los números están repartidos: Meta dice una cosa, la tienda cobró otra. Ventaviva junta las dos y muestra lo que te queda.

> Los datos de las capturas son inventados. Podés ver ese mismo ejemplo en el programa sin conectar nada.

## Qué muestra

- **Resumen:** facturación, gasto, retorno (ROAS) con cobros reales, ganancia y lo que necesita atención.
- **Anuncios:** cuáles venden, cuáles gastan sin vender y qué estilo rinde más.
- **Mapa:** un globo con gasto y compras por país y provincia.
- **Tiendas:** visitas, llegadas al pago, compras, casilla y oferta post-compra.
- **Público y horarios:** a qué hora compran, edades, lugares y aparatos.
- **Cambios:** qué pasó 7 días antes y después de cada cambio.
- **Ganancia:** lo que queda después de anuncios, comisiones y gastos fijos.
- **Simulador:** cuánto facturarías si movés presupuesto, retorno o ticket.
- **Consejos:** propuestas escritas por Claude con tus números. Las aplicás vos.
- **Tareas, ideas y avisos**, con Telegram opcional.
- **MCP propio**, para preguntarle a Claude Code por tus números.

| Anuncios | Mapa |
|---|---|
| ![Anuncios](documentos/capturas/anuncios.png) | ![Mapa](documentos/capturas/mapa.png) |
| **Ganancia** | **Modo oscuro** |
| ![Ganancia](documentos/capturas/ganancia.png) | ![Modo oscuro](documentos/capturas/oscuro.png) |

## Instalar

1. Bajá el instalador de [Versiones](https://github.com/TomasRiat/ventaviva/releases) y abrilo. No pide permisos de administrador.
2. Windows puede avisar que no conoce al autor, porque el instalador no está firmado. Si querés seguir: «Más información» y «Ejecutar de todas formas». También podés [compilarlo vos](CONTRIBUIR.md).
3. Tocá «Ver un ejemplo con datos inventados» para conocerlo, o conectá tus cuentas.

## Conectar tus cuentas

Los datos llegan a través de [Claude Code](https://code.claude.com/docs/es/setup), con los conectores oficiales de cada plataforma. Necesitás:

- **Claude Code** instalado y con tu cuenta.
- **Impultienda** con plan Max o Unlimited, que es el que habilita su conector.
- **Meta Ads**, opcional.

En una terminal:

```
claude mcp add --scope user --transport http impultienda https://mcp.impultienda.ar/mcp
claude mcp add --scope user --transport http meta-ads https://mcp.facebook.com/ads
```

Después abrí `claude`, escribí `/mcp`, elegí cada uno y autorizalo en el navegador. Los nombres tienen que ser esos, `impultienda` y `meta-ads`.

En Ventaviva, la pestaña **Ajustes** comprueba las conexiones y te deja elegir la cuenta publicitaria. La primera actualización tarda entre 5 y 10 minutos.

## Preguntarle a Claude por tus números

Ventaviva también tiene su propio MCP: desde Claude Code podés preguntar «¿cuánto me quedó esta semana?», «¿qué anuncio gasta sin vender?» o «¿sirvió subir el precio?». En Ajustes está la línea para copiar, que en PowerShell es:

```
claude mcp add --scope user ventaviva "$env:LOCALAPPDATA\Ventaviva\ventaviva.exe" mcp
```

| Consulta | Qué trae |
|---|---|
| `resumen` | Ventas, gasto, ROAS, ganancia real y alertas |
| `anuncios` | Cada anuncio, con filtro por nombre y si está prendido |
| `tiendas` | Visitas, pagos, compras y carritos de cada tienda |
| `cambios` | Los 7 días de antes y de después de cada cambio |
| `panorama` | Todo resumido, para un análisis a fondo |
| `consejos` | Los últimos consejos escritos |

Lee lo que ya está guardado en tu PC, así que no vuelve a consultar a Meta ni a Impultienda. Es solo lectura: Claude no puede cambiar nada por acá.

## Cuánto consume

Ventaviva es gratis, pero cada actualización usa el plan o el saldo de tu cuenta de Claude. Por eso la actualización automática viene apagada.

Como referencia, con 14 tiendas, cada 15 minutos de 8 a 23 y con consejos dos veces por día, medimos el equivalente a unos US$ 3 por día. Con menos tiendas o menos seguido, baja.

## Tus datos

- **Solo lee.** No cambia nada en Meta ni en Impultienda. Los consejos son propuestas.
- **Se guarda en tu PC**, en `%APPDATA%\Ventaviva`. No hay servidor nuestro, cuentas ni estadísticas de uso.
- **Pasa por Claude.** Las consultas las hace tu Claude Code y para los consejos se le mandan los números resumidos. Vale la política de privacidad de tu plan de Claude.
- **Telegram** es opcional. Si lo conectás, los avisos pasan por sus servidores.
- El panel solo se puede abrir desde tu PC y no responde a otras páginas abiertas en el navegador.
- La clave del bot de Telegram queda sin cifrar en tu carpeta de datos, protegida por tu usuario de Windows.

Para borrar todo, desinstalá el programa y borrá las carpetas `%APPDATA%\Ventaviva` y `%LOCALAPPDATA%\Ventaviva`.

## Qué no hace todavía

- Solo funciona en Windows.
- Los días se cortan con la hora de Argentina y los montos van en dólares.
- La única tienda es Impultienda y los únicos anuncios son los de Meta.
- Las comisiones de cobro vienen estimadas: corregilas en Ganancia.
- Meta no siempre entrega el video de un anuncio. Si tenés los tuyos en una carpeta y [ffmpeg](https://ffmpeg.org) instalado, los busca ahí.

Lo que sigue está en la [hoja de ruta](documentos/ARQUITECTURA.md#hacia-dónde-va).

## Participar

Contá errores e ideas en [Issues](https://github.com/TomasRiat/ventaviva/issues), **sin datos reales de tu negocio**. Para tocar el código, empezá por [CONTRIBUIR.md](CONTRIBUIR.md) y [cómo está hecho](documentos/ARQUITECTURA.md).

## Licencia

[MIT](LICENSE). Tipografías y mapas de terceros en [licencias](licencias/LEEME.md).

Proyecto independiente. No está afiliado a Anthropic, Meta ni Impultienda; sus nombres son marcas de cada empresa.

---

**In English:** Ventaviva is a local Windows dashboard (Rust + Tauri) for people who sell digital products with Meta ads. It matches real store sales with ad spend, shows true profit and writes read-only suggestions, using your own Claude Code and its official connectors. The interface is in Spanish. Run `cargo run -- --servidor --ejemplo` to try it with made-up data.
