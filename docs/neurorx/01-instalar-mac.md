# Instalar Handy NeuroRX en Mac

## 1. Saber qué Mac tienes

Menú > **Acerca de esta Mac**.

- Si dice **Chip Apple M1, M2, M3 o M4**, descarga `handy-neurorx-aarch64-apple-darwin`.
- Si dice **Procesador Intel**, descarga `handy-neurorx-x86_64-apple-darwin`.

## 2. Descargar e instalar

1. Descarga el archivo desde GitHub (ver "Cómo se fabrican los instaladores" en el [LEEME](00-LEEME.md)). Llega como `.zip`.
2. Doble clic al `.zip`. Sale un archivo `.dmg`.
3. Doble clic al `.dmg` y arrastra **Handy NeuroRX** a la carpeta **Aplicaciones**.

## 3. Primera apertura (el Mac lo va a bloquear)

El programa no está firmado con un certificado de Apple de pago, así que macOS lo bloquea la primera vez. Es normal.

1. Abre **Aplicaciones** y haz doble clic a **Handy NeuroRX**. Saldrá un aviso de que no se puede verificar. Dale **Listo** o **Cancelar**.
2. Ve a **Configuración del Sistema > Privacidad y seguridad**, baja hasta el final y pulsa **Abrir igualmente** junto a Handy NeuroRX. Pon tu contraseña.
3. Vuelve a abrirlo y confirma **Abrir**.

Si no aparece el botón, abre la app **Terminal** y pega esto:

```bash
xattr -dr com.apple.quarantine "/Applications/Handy NeuroRX.app"
```

## 4. Permisos

La primera vez Handy NeuroRX te guía para darle dos permisos. Los dos son necesarios:

- **Micrófono**: para escucharte.
- **Accesibilidad**: para escribir el texto donde está el cursor (RIS, Word, el navegador) y para que funcione el atajo de teclado.

Si algo falla después, revisa en **Configuración del Sistema > Privacidad y seguridad > Micrófono** y **> Accesibilidad** que Handy NeuroRX esté activado.

## 5. Elegir el modelo de voz

Al abrirlo por primera vez te pide descargar un modelo. En Mac con chip Apple recomiendo **Whisper Turbo** o **Whisper Large**: son los que mejor aprovechan la lista de términos médicos. La descarga se hace una sola vez.

## 6. Dejarlo a un clic

Sigue con [Configurarlo para trabajar como Dragon](03-configurar-como-dragon.md).
