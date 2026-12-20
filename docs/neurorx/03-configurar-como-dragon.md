# Configurarlo para trabajar como Dragon

La idea: un clic al icono, se abre, y con una tecla o un pedal enciendes y apagas el micrófono mientras escribes el informe en el RIS.

## 1. Cómo se trabaja

1. Pon el cursor donde va el texto (RIS, Word, plantilla).
2. Pulsa tu atajo. Aparece un indicador de que está grabando.
3. Dicta.
4. Pulsa el atajo otra vez. El texto aparece donde estaba el cursor.

A diferencia de Dragon, el texto no sale palabra por palabra mientras hablas: sale completo al detener. Conviene dictar por párrafos o por bloques (hallazgos, conclusión).

## 2. Ajustes recomendados

Abre la ventana de Handy NeuroRX (clic al icono).

**General**

- **Atajos de Handy**: elige una tecla que no uses para otra cosa. En Mac funciona bien `Opción + Espacio`; en Windows, `Ctrl + Espacio` o una tecla de función como `F9`.
- **Modo de activación: Alternar**. Tocas una vez para empezar y otra para detener, como el botón del micrófono de Dragon. Si prefieres mantener la tecla apretada mientras hablas, elige **Mantener**. **Automático** hace las dos cosas.
- **Idioma: Español** (ya viene así).

**Avanzado**

- **Perfil de estudio**: elige el perfil según lo que vayas a leer (cerebro, ictus, tumores, cabeza y cuello, oído, órbita y senos, columna...). Carga los términos difíciles de ese tipo de estudio en "Palabras personalizadas". Cámbialo cuando cambies de tipo de estudio, como cambiarías de plantilla.
- **Palabras personalizadas**: ahí puedes agregar o quitar términos a mano. No pases de unos 40: Whisper solo lee el final de la lista y descarta el resto sin avisar. Más detalles en el [diccionario](../../diccionario/LEEME.md).
- **Iniciar al arranque**: actívalo si quieres que esté listo apenas prendes la computadora, como Dragon.
- **Mostrar icono de bandeja**: déjalo activo. Queda en la barra de menú (Mac) o junto al reloj (Windows) y de ahí abres la configuración o cambias de modelo.
- **Método de pegado**: si en el RIS web el texto no aparece, prueba otra opción de portapapeles.

## 3. Modo manos libres (comandos de voz)

En **General > Modo manos libres**. Con el modo encendido:

- Di **"abrir micrófono"** (o "activar micrófono"). Suena el aviso de inicio y aparece el indicador.
- Dicta normalmente. Cada vez que haces una pausa de casi un segundo, el texto de esa frase se escribe donde está el cursor.
- Di **"cerrar micrófono"** (o "pausar micrófono") al final de una frase o sola. Esa frase no se escribe y deja de escribir.
- El atajo de teclado también abre y cierra el micrófono en este modo.
- **Botón en la barra de arriba del Mac** (donde están la batería y el Wi-Fi): un clic al icono de Handy NeuroRX abre o cierra el micrófono. El icono cambia cuando el micrófono está abierto. El menú del icono queda en el clic derecho (o Control + clic). En Windows, el mismo clic en el icono junto al reloj.

Con el micrófono "cerrado" Handy sigue oyendo, solo para reconocer "abrir micrófono", y no escribe nada. Para evitar que se active por una conversación, solo reacciona si la frase se dice sola o casi sola. En Mac verás el punto naranja de micrófono encendido mientras el modo esté activo. Para apagarlo del todo, desactiva el interruptor.

## 4. Un pedal o un botón físico

Cualquier pedal USB o botón programable (Stream Deck, mouse con botones extra) sirve si lo configuras para enviar la misma tecla de tu atajo. Es lo más parecido a un micrófono de dictado tipo SpeechMike.

También puedes encender y apagar la grabación con un comando:

- Mac: `"/Applications/Handy NeuroRX.app/Contents/MacOS/handy" --toggle-transcription`
- Windows: `"%LOCALAPPDATA%\Handy NeuroRX\handy.exe" --toggle-transcription` (si lo instalaste para todos los usuarios, está en `C:\Program Files\Handy NeuroRX\`)

Eso permite asignarlo a botones de programas que ejecutan comandos.

## 5. Cuidados

- Revisa siempre el texto antes de firmar.
- Todo el dictado se procesa en tu equipo. Si activas el **Post procesamiento** con un proveedor en internet, el texto sí sale de tu equipo: no lo uses con datos de pacientes salvo que sea un modelo local.
