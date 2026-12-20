# Diccionario de Handy NeuroRX

Unos 2.400 términos de neurorradiología, cabeza y cuello y medicina general, en tomografía y resonancia magnética, organizados en 17 archivos por tema (`01-secuencias-rm.txt` a `17-medicina-general.txt`).

## Por qué no se cargan todos a la vez

Whisper, el motor de voz, solo lee los últimos **224 tokens** de su lista de vocabulario (un token es un trozo de palabra; un término médico en español gasta entre 3 y 8). Si la lista es más larga, descarta el principio sin avisar. En la práctica caben unos 35 a 40 términos.

Por eso el diccionario completo es la **fuente** y lo que se carga en la app son **perfiles** por tipo de estudio, en `perfiles/`:

| Perfil                         | Para                                                       |
| ------------------------------ | ---------------------------------------------------------- |
| Cerebro                        | RM y TC de cerebro general (viene cargado por defecto)     |
| Ictus y vascular               | Código ictus, angioTC, perfusión, aneurismas               |
| Tumores                        | Gliomas OMS 2021, perfusión, espectroscopía                |
| Desmielinizante e infección    | EM, NMOSD, MOGAD, encefalitis, infecciones                 |
| Demencia y epilepsia           | Atrofia, parkinsonismos, epilepsia, metabólicas            |
| Cabeza y cuello                | Faringe, laringe, espacios cervicales, glándulas, ganglios |
| Oído y hueso temporal          | TC y RM de peñascos y conducto auditivo interno            |
| Órbita, senos y base de cráneo | Órbita, senos paranasales, base de cráneo, trauma facial   |
| Columna                        | RM y TC de columna y médula                                |

En la app: **Avanzado > Perfil de estudio**. Al elegir uno, reemplaza la lista de "Palabras personalizadas".

## Qué palabras van en un perfil

Las que Whisper escribe mal: epónimos (Fazekas, Koedam, Onodi), siglas (SWI, NMOSD, TICI), términos raros (leucoaraiosis, mielomalacia). Las palabras médicas comunes (cerebelo, hipocampo, hidrocefalia) Whisper ya las conoce y gastan espacio.

## Cambiar un perfil

1. Edita el archivo en `perfiles/` (una palabra o frase por línea).
2. Ejecuta `python3 scripts/neurorx-perfiles.py` para pasarlo a la app.
3. Fabrica de nuevo los instaladores.
