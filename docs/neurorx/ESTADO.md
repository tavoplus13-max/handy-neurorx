# Estado del proyecto Handy NeuroRX

Notas para retomar el trabajo en una sesión nueva de Claude Code.

## Quién y para qué

- Usuario: neurorradiólogo (neuro, cabeza y cuello, TC y RM, incluidas secuencias especiales). Quiere reemplazar a Dragon por Handy NeuroRX en su MacBook Pro M1 y en un PC con Windows.
- No es programador: explicar en español sencillo, paso a paso.
- Usa sus propias plantillas en el sistema donde trabaja; Handy solo tiene que escribir bien donde está el cursor.

## Hecho

- Fork de Handy (cjpais/Handy, MIT). Remoto `upstream` = Handy original, para traer actualizaciones.
- Nombre "Handy NeuroRX", identificador `com.neurorx.handy`, ejecutable `handy`, icono en `branding/`.
- Español por defecto; actualizador de Handy apagado por defecto (si no, instalaría Handy encima).
- Diccionario de ~2.400 términos en `diccionario/` y 9 perfiles de menos de 200 tokens de Whisper en `diccionario/perfiles/`. Selector "Perfil de estudio" en Avanzado (`src/components/settings/CustomWords.tsx`, `src/lib/neurorxProfiles.ts` generado con `scripts/neurorx-perfiles.py`).
- Workflow manual `.github/workflows/neurorx-instaladores.yml`: instaladores sin firmar para Mac (Apple e Intel) y Windows. `build.yml` ajustado para no exportar variables de firma de Apple vacías.
- Guías en `docs/neurorx/`.

- Probado en MacBook Pro M1 el 2026-12-20: instala, abre y dicta bien con el modelo Cohere Transcribe 2.

## Pendiente

- Probar en Mac M1 y en Windows (instalación, permisos, precisión con los perfiles).
- Comprobar el modo de transcripción en tiempo real (streaming) de Handy y si escribe directo en el campo de texto.
- Modo manos libres (`src-tauri/src/hands_free.rs`, setting `hands_free_mode`): programado, sin probar en hardware real. Botón grande de micrófono pendiente.
- Icono de bandeja/barra de menú con el diseño NeuroRX.
- Corrección posterior con el diccionario completo.

## Actualización 2026-12-20 (tarde)
- Instaladores con manos libres + clic en icono + menú "Vocabulario...": run 50597547863 (Mac M1 = aarch64, Windows = x86_64-pc-windows-msvc).
- Comprobado: Cohere Transcribe 2 NO usa vocabulario en transcribe-cpp. Recomendar Whisper Large v3 Turbo (o Parakeet TDT v3) + perfil de estudio.
- Pendiente: icono verde/rojo, importar informes tipo Dragon, diccionario médico para el corrector de macOS (~/Library/Spelling/LocalDictionary).
