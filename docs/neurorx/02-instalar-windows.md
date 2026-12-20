# Instalar Handy NeuroRX en Windows

Funciona en Windows 10 y 11 de 64 bits.

## 1. Descargar

1. Descarga `handy-neurorx-x86_64-pc-windows-msvc` desde GitHub (ver "Cómo se fabrican los instaladores" en el [LEEME](00-LEEME.md)). Llega como `.zip`.
2. Clic derecho al `.zip` > **Extraer todo**. Dentro hay dos instaladores. Usa el `.exe` (el `.msi` es para instalaciones administradas por sistemas).

## 2. Instalar (Windows lo va a frenar)

El instalador no lleva una firma digital de pago, así que aparece la pantalla azul de **SmartScreen**: "Windows protegió su PC".

1. Clic en **Más información**.
2. Clic en **Ejecutar de todas formas**.
3. Sigue el instalador con **Siguiente** hasta terminar.

En computadoras del hospital o de la empresa, el área de sistemas puede tener bloqueada la instalación. En ese caso hay que pedirles permiso.

## 3. Micrófono

**Configuración > Privacidad y seguridad > Micrófono**: activa "Acceso al micrófono" y "Permitir que las aplicaciones de escritorio accedan al micrófono".

## 4. Elegir el modelo de voz

Al abrirlo por primera vez te pide descargar un modelo:

- Con tarjeta de video dedicada (NVIDIA o AMD): **Whisper Turbo** o **Whisper Large**.
- Sin tarjeta de video o en laptop sencilla: **Parakeet V3** (rápido en procesador) o **Whisper Small**.

Whisper aprovecha mejor la lista de términos médicos. Si va lento, prueba un modelo más pequeño.

## 5. Icono en el escritorio y en la barra de tareas

- Si el instalador no creó el acceso directo: menú Inicio, busca **Handy NeuroRX**, clic derecho > **Abrir ubicación del archivo**, clic derecho al acceso > **Enviar a > Escritorio (crear acceso directo)**.
- Para tenerlo en la barra de tareas: menú Inicio, clic derecho a **Handy NeuroRX** > **Anclar a la barra de tareas**.

## 6. Dejarlo a un clic

Sigue con [Configurarlo para trabajar como Dragon](03-configurar-como-dragon.md).
