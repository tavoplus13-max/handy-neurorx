# Handy NeuroRX

Versión de Handy adaptada para dictado de informes de neurorradiología, pensada para reemplazar a Dragon en Mac y en Windows.

Handy es un programa de dictado de código abierto (licencia MIT, autor original CJ Pais, github.com/cjpais/Handy). Todo el reconocimiento de voz corre en tu propia computadora, así que el audio no sale del equipo.

## Qué cambia respecto a Handy original

- Se llama **Handy NeuroRX** y tiene icono propio (micrófono con la etiqueta NeuroRX).
- Se instala aparte: puede convivir con Handy original sin mezclar la configuración.
- Viene en español por defecto.
- Trae un [diccionario](../../diccionario/LEEME.md) de unos 2.400 términos de neurorradiología, cabeza y cuello y medicina general, y 9 perfiles por tipo de estudio que se cargan con un clic en **Avanzado > Perfil de estudio**. Viene cargado el perfil de cerebro.
- Las actualizaciones automáticas de Handy están apagadas. Si estuvieran activas, reemplazarían esta versión por Handy normal.

## Guías

1. [Instalar en Mac](01-instalar-mac.md)
2. [Instalar en Windows](02-instalar-windows.md)
3. [Configurarlo para trabajar como Dragon](03-configurar-como-dragon.md)
4. [Lo que sigue: comandos de voz y botón de micrófono](04-plan.md)

## Cómo se fabrican los instaladores

No hace falta compilar nada en tus computadoras. GitHub fabrica los instaladores:

1. Entra al repositorio en github.com y abre la pestaña **Actions**.
2. A la izquierda elige **NeuroRX - Instaladores Mac y Windows**.
3. Botón **Run workflow** y luego otra vez **Run workflow**.
4. Espera a que termine (entre 20 y 40 minutos). Al final de la página del proceso aparecen tres archivos para descargar:
   - `handy-neurorx-aarch64-apple-darwin`: Mac con chip Apple (M1, M2, M3, M4).
   - `handy-neurorx-x86_64-apple-darwin`: Mac con procesador Intel.
   - `handy-neurorx-x86_64-pc-windows-msvc`: Windows.

Los archivos se guardan 30 días. Si el repositorio es privado, GitHub cobra los minutos de Mac multiplicados por 10 contra la cuota gratis mensual. Por eso conviene correr el proceso solo cuando haya cambios.

## Aviso

Es una herramienta de dictado, no un dispositivo médico. Revisa siempre el texto antes de firmar el informe.
