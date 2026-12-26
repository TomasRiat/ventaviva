# Seguridad

Si encontrás una falla, no abras un Issue: contala en privado desde [Security → Report a vulnerability](https://github.com/TomasRiat/ventaviva/security/advisories/new). No incluyas datos reales de tu negocio ni claves.

Se corrige siempre en la última versión.

## Qué cuida la app

- El servidor escucha solo en `127.0.0.1` y rechaza pedidos de cualquier otra página, incluso de otras apps de la misma PC abiertas en el navegador.
- La página no carga código de afuera y solo lee archivos de su propia carpeta.
- Las consultas a Meta e Impultienda son de lectura. Claude Code recibe una lista cerrada de herramientas en cada corrida.
- No pide ni guarda contraseñas ni el acceso de Claude, Meta o Impultienda.

## Qué no cubre

- Otro programa que corra con tu usuario de Windows puede leer tus archivos, incluida la carpeta de datos.
- El instalador todavía no está firmado. Compará su SHA-256 con el que figura en cada versión.
