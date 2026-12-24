<!-- docs/faire-guide.mjs -->
# Starled: Guía

[Français](guide.fr.md) · [English](guide.md) · [Deutsch](guide.de.md) · **Español**

## Descubrir Starled

Starled lee lo que Star Citizen comunica sobre tu nave y elige el color de los 20 LED de cada joystick. Nunca pulsa nada por ti y nada sale de tu PC.

- **Efectos**: Una regla sencilla: cuando pasa algo, reproduce una animación en ciertos LED. Hay unos 70 listos.
- **Blueprints**: Tu propia lógica, con bloques unidos por cables. Para todo lo que un efecto sencillo no puede hacer.
- **Animaciones**: Tus animaciones, pintadas paso a paso, LED por LED.
- **Fabricantes**: Los colores de cada marca de nave. Cambian solos cuando cambias de nave.
- **Prueba**: Una nave simulada para probarlo todo sin abrir el juego.
- **Joysticks**: El estado de tus joysticks, la iluminación de fábrica y el joystick único.
- **Ajustes**: La conexión con el juego, los botones observados, el brillo, el idioma y el registro.

Cada cambio se aplica al instante en tus joysticks reales y se guarda solo. «Deshacer» vuelve atrás.

## Tu primer efecto

![](captures/guide-effect-en.jpg)

El objetivo: un destello rojo en el anillo cuando te dan en el casco. Son dos minutos.

1. Abre «Efectos» y haz clic en «Nuevo efecto», debajo de la lista. Ponle un nombre.
2. «Cuándo»: elige «Casco alcanzado». Un evento ocurre una vez, un estado dura mientras sea verdadero.
3. «Animación»: elige «Destello».
4. «LED»: haz doble clic en «Anillo» para dejar solo ese. Un clic añade o quita un grupo, y los ocho botones se eligen uno por uno.
5. «Colores»: elige un rojo fijo. Un color del fabricante, en cambio, seguiría a tu nave.
6. Haz clic en «Probar en continuo» y mueve «Velocidad» y «Duración»: tus joysticks responden al instante.
7. «Prioridad»: si dos efectos quieren el mismo LED, gana la más alta.

¿Quieres más? «Personalizar» convierte la animación en pasos que puedes repintar.

## Tu primer blueprint

![](captures/guide-blueprint-en.jpg)

El objetivo: cuando disparas, el pulgar del joystick derecho late del beige al naranja.

1. En «Blueprints», abre «Mis blueprints ▾», luego «Nuevo blueprint…» y «Vacío».
2. Clic derecho en el plano: añade «Estado del juego» y elige «Disparo de armas». Es verdadero mientras disparas.
3. Añade «Encender». En «LED», haz doble clic en «Arriba (pulgar)». En «Stick», elige «Derecha».
4. Arrastra un cable desde la toma roja de «Estado del juego» hasta «Activo». El pulgar ya se enciende al disparar.
5. Añade «Mezclar», con beige en A y naranja en B. Conéctalo a «Color» del bloque «Encender».
6. Añade «Onda», forma «Sube y cae», «Veces por segundo» a 10. Conéctala a «Dosis»: el color late diez veces por segundo.
7. Haz clic en «Probar en continuo» para verlo sin jugar. Para el juego, enseña antes tu gatillo a Starled: «Ajustes», línea «Disparo».
8. Para terminar, añade «Variable», de 1 a 15, y conéctala a «Veces por segundo»: su control ajusta la velocidad.

## Condiciones: si, entonces, si no

Una condición limita lo que pasa: pulso este botón mientras suena una alerta, entonces haz otra cosa. Hay dos maneras de hacerlo.

1. En un efecto, en la línea «Solo si», haz clic en «+ Condición».
2. Elige un botón pulsado, un efecto en marcha o un estado del juego. Hasta cuatro condiciones, y todas deben cumplirse.
3. Haz clic en una condición para pedir lo contrario: se vuelve roja y empieza por No.
4. Para reaccionar solo a un botón, pon «Cuándo» en «Siempre» y añade el botón como condición.

Con un evento, las condiciones cuentan en el instante en que ocurre. Con un estado, cuentan todo el tiempo.

Para un si no, usa un blueprint: «Botón del joystick» lanza la acción, «Efecto en marcha» da la condición y «Si… si no» elige lo que sigue.

## Cables y gestos

Un blueprint se lee de izquierda a derecha: lo que pasa, lo que haces con ello y luego los LED. Una toma solo se conecta con otra del mismo tipo.

- **Acción**: Blanco. Un impulso en un instante preciso: hazlo ahora.
- **Sí o no**: Rojo. Verdadero o falso, en cada instante.
- **Un número**: Verde. A menudo de 0 a 1: 0 = vacío o apagado, 1 = lleno.
- **Un color**: Amarillo. Fijo, o el del fabricante de tu nave.

Rojo y verde van juntos: verdadero vale 1, falso vale 0, y un número por encima de 0,5 cuenta como verdadero. Una entrada sin cable conserva el valor escrito en el bloque.

- **Conectar**: Arrastra de una toma a otra. Suelta en el vacío: Starled propone los bloques que encajan.
- **Cortar un cable**: Alt + clic en el cable.
- **Desplazarse**: Mantén el botón derecho, o espacio. Rueda para el zoom, F para verlo todo.
- **Copiar bloques**: Rodéalos con el ratón, luego Ctrl+C y Ctrl+V, o Ctrl+D para duplicar.
- **Ampliar los joysticks**: Arrastra el borde izquierdo de su panel. Doble clic en él para volver al tamaño inicial.

## Todos los bloques

**Eventos**: Evento del juego, Estado que cambia, Condición que cambia, Botón del joystick, Cada…, Al iniciar

### Evento del juego

Sale una vez, en el instante en que el juego señala el evento.

*Ejemplo: Un destello blanco con cada impacto en el escudo.*

- **Entradas**: –
- **Salidas**: Acción

### Estado que cambia

Sale cuando un estado del juego empieza y luego cuando termina.

*Ejemplo: Una animación cuando empieza el impulso y otra cuando termina.*

- **Entradas**: –
- **Salidas**: Empieza (acción), Termina (acción)

### Condición que cambia

Sale en el instante en que la condición pasa a ser verdadera, o vuelve a ser falsa.

*Ejemplo: Avisar una sola vez cuando el casco baja del 30 %.*

- **Entradas**: Condición (sí o no)
- **Salidas**: Pasa a verdadera (acción), Pasa a falsa (acción)

### Botón del joystick

Haz clic en Aprender y pulsa el botón que quieras. La herramienta lo observa, nunca pulsa por ti.

*Ejemplo: Cambiar el ambiente de la cabina con un botón libre del joystick.*

- **Entradas**: –
- **Salidas**: Pulsado (acción), Soltado (acción), Mantenido (sí o no)

### Cada…

Sale a intervalos regulares mientras «Activo» sea verdadero.

*Ejemplo: Un destello cada dos segundos mientras se acerca un misil.*

- **Entradas**: Activo (sí o no), Segundos (un número)
- **Salidas**: Acción

### Al iniciar

Sale una vez, cuando el blueprint se pone en marcha.

*Ejemplo: Dar su valor inicial a un contador.*

- **Entradas**: –
- **Salidas**: Acción

**Juego**: Estado del juego, Efecto en marcha, Valor del juego, Medida, Fabricante, Nombre de la nave

### Estado del juego

Verdadero mientras dure el estado.

*Ejemplo: Encender el anillo mientras estás a los mandos.*

- **Entradas**: –
- **Salidas**: Sí o no

### Efecto en marcha

Verdadero mientras un efecto u otro blueprint está en marcha. «Margen» lo mantiene unos segundos tras el final.

*Ejemplo: Un botón que lanza una explosión durante una alerta de misil, y un simple destello si no.*

- **Entradas**: Margen (un número)
- **Salidas**: Empieza (acción), Termina (acción), Sí o no

### Valor del juego

De 0 a 1: 1 = lleno. «Conocido» es falso si la nave no da este valor.

*Ejemplo: Enrojecer el anillo a medida que baja el escudo.*

- **Entradas**: –
- **Salidas**: Un número, Conocido (sí o no)

### Medida

Latidos por segundo, o disparos por segundo estimados del arma.

*Ejemplo: Hacer latir un LED al ritmo del corazón de tu personaje.*

- **Entradas**: –
- **Salidas**: Un número

### Fabricante

Verdadero si la nave es de este fabricante.

*Ejemplo: Un efecto solo para las naves Drake.*

- **Entradas**: –
- **Salidas**: Sí o no

### Nombre de la nave

Verdadero si el nombre de la nave contiene este texto, por ejemplo «gladius».

*Ejemplo: Un efecto que solo se reproduce en tu Gladius.*

- **Entradas**: –
- **Salidas**: Sí o no

**Lógica**: Y, O, No, Comparar, Elegir un número, Elegir un color

### Y

Verdadero si todo es verdadero.

*Ejemplo: Alerta solo si estás volando y el escudo está bajo.*

- **Entradas**: A (sí o no), B (sí o no), C (sí o no)
- **Salidas**: Sí o no

### O

Verdadero si al menos uno es verdadero.

*Ejemplo: El mismo rojo para un misil o un casco crítico.*

- **Entradas**: A (sí o no), B (sí o no), C (sí o no)
- **Salidas**: Sí o no

### No

Invierte la condición.

*Ejemplo: Apagar un efecto durante el viaje cuántico.*

- **Entradas**: Sí o no
- **Salidas**: Sí o no

### Comparar

Compara dos números.

*Ejemplo: Saber si el escudo está por debajo de 0,3.*

- **Entradas**: A (un número), B (un número)
- **Salidas**: Sí o no

### Elegir un número

Da A si la condición es verdadera, si no B.

*Ejemplo: Una onda rápida en combate y lenta el resto del tiempo.*

- **Entradas**: Condición (sí o no), Si es verdadero (un número), Si no (un número)
- **Salidas**: Un número

### Elegir un color

Da A si la condición es verdadera, si no B.

*Ejemplo: Rojo si se acerca un misil; si no, el color de la nave.*

- **Entradas**: Condición (sí o no), Si es verdadero (un color), Si no (un color)
- **Salidas**: Un color

**Flujo**: Si… si no, Secuencia, Esperar, Repetir, Alternar, No más a menudo que, Al azar, Cambiar una variable, Sumar a una variable

### Si… si no

Envía la acción por un lado u otro según la condición.

*Ejemplo: Con un impacto: destello naranja si aguanta el escudo; si no, rojo.*

- **Entradas**: Acción, Condición (sí o no)
- **Salidas**: Verdadero (acción), Falso (acción)

### Secuencia

Lanza las salidas en orden, en el mismo instante.

*Ejemplo: Un solo evento que lanza un destello y suma 1 a un contador.*

- **Entradas**: Acción
- **Salidas**: 1 (acción), 2 (acción), 3 (acción), 4 (acción)

### Esperar

Deja pasar tiempo antes de seguir. Una acción recibida durante la espera se ignora.

*Ejemplo: Encender el anillo medio segundo después del logo.*

- **Entradas**: Acción, Segundos (un número)
- **Salidas**: Acción

### Repetir

Lanza «Cada vez» varias veces y luego «Terminado».

*Ejemplo: Tres destellos seguidos cuando te lanzan un misil.*

- **Entradas**: Acción, Veces (un número), Segundos entre (un número)
- **Salidas**: Cada vez (acción), Terminado (acción), N.º de vuelta (un número)

### Alternar

Una vez A, una vez B. «En A» recuerda la posición.

*Ejemplo: Un mismo botón enciende y apaga un ambiente.*

- **Entradas**: Acción
- **Salidas**: A (acción), B (acción), En A (sí o no)

### No más a menudo que

Deja pasar una acción y bloquea las siguientes durante el tiempo indicado.

*Ejemplo: Evitar que diez impactos por segundo lancen diez animaciones.*

- **Entradas**: Acción, Segundos (un número)
- **Salidas**: Acción

### Al azar

Sale por A o por B, por sorteo.

*Ejemplo: Mezclar dos destellos distintos sin un orden previsible.*

- **Entradas**: Acción, Probabilidad de A (un número)
- **Salidas**: A (acción), B (acción)

### Cambiar una variable

Guarda un número en memoria con un nombre.

*Ejemplo: Poner a cero un contador de impactos al despegar.*

- **Entradas**: Acción, Valor (un número)
- **Salidas**: Acción

### Sumar a una variable

Suma (o resta, si es negativo) y se queda entre los dos límites.

*Ejemplo: Contar los impactos recibidos, hasta 5.*

- **Entradas**: Acción, Sumar (un número), Mínimo (un número), Máximo (un número)
- **Salidas**: Acción

**Números**: Variable, Cálculo, Función, Cambiar de escala, Suavizar

### Variable

Un número guardado en memoria. Ajústalo con el control, o conecta un cable a «Valor» para que siga un resultado.

*Ejemplo: Un control que ajusta la velocidad de una onda, o el contador de impactos mostrado en el anillo.*

- **Entradas**: Valor (un número)
- **Salidas**: Un número

### Cálculo

Operación entre dos números.

*Ejemplo: Multiplicar dos ondas para un latido irregular.*

- **Entradas**: A (un número), B (un número)
- **Salidas**: Un número

### Función

Transforma un número.

*Ejemplo: Con 1 − x, un LED se enciende cuando se vacía un indicador.*

- **Entradas**: Un número
- **Salidas**: Un número

### Cambiar de escala

Lleva un número de un rango a otro, sin salirse.

*Ejemplo: Convertir un escudo de 0 a 1 en una velocidad de 5 a 0,4.*

- **Entradas**: Número (un número), De (un número), a (un número), Hacia (un número), a (un número)
- **Salidas**: Un número

### Suavizar

Sigue el número con retraso, en vez de saltar.

*Ejemplo: Un indicador que se desliza en vez de saltar con cada impacto.*

- **Entradas**: Número (un número), Segundos (un número)
- **Salidas**: Un número

**Tiempo**: Onda, Titileo, Cronómetro

### Onda

Va y viene entre 0 y 1. El desfase permite que la onda recorra los LED.

*Ejemplo: Hacer respirar un LED, o que una luz recorra el anillo.*

- **Entradas**: Veces por segundo (un número), Desfase (un número)
- **Salidas**: Un número

### Titileo

Número al azar entre 0 y 1 que cambia con suavidad. Distinto en cada LED si «Por LED» está marcado.

*Ejemplo: Una hoguera, o un neón dañado cuando el casco está bajo.*

- **Entradas**: Veces por segundo (un número)
- **Salidas**: Un número

### Cronómetro

Segundos transcurridos desde que la condición es verdadera, si no 0.

*Ejemplo: Una luz que aumenta poco a poco mientras disparas.*

- **Entradas**: Condición (sí o no)
- **Salidas**: Un número

**Colores**: Color, Mezclar, Arcoíris, Intensidad

### Color

Color fijo, o del fabricante de la nave.

*Ejemplo: Un mismo color enviado a varios bloques.*

- **Entradas**: –
- **Salidas**: Un color

### Mezclar

0 da A, 1 da B, y entre los dos una mezcla.

*Ejemplo: Pasar del azul al rojo según el escudo.*

- **Entradas**: A (un color), B (un color), Dosis (un número)
- **Salidas**: Un color

### Arcoíris

Fabrica un color. El tono recorre los colores de 0 a 1.

*Ejemplo: Con la posición del LED, un arcoíris en el anillo.*

- **Entradas**: Tono (un número), Saturación (un número), Intensidad (un número)
- **Salidas**: Un color

### Intensidad

Oscurece un color: 1 = tal cual, 0 = apagado.

*Ejemplo: Mantener el color de la nave, pero muy tenue.*

- **Entradas**: Color (un color), Intensidad (un número)
- **Salidas**: Un color

**LED**: Posición del LED, Encender, Animar, Reproducir una vez

### Posición del LED

Dónde está el LED que se está calculando: el efecto puede cambiar de un LED a otro.

*Ejemplo: Conectada al desfase de una onda, la luz gira alrededor del anillo.*

- **Entradas**: –
- **Salidas**: Alrededor del anillo (un número), Izquierda → derecha (un número), Delante → piloto (un número), Distancia a la palanca (un número), Stick derecho (sí o no)

### Encender

Colorea los LED mientras «Activo» sea verdadero. Todo lo que llega aquí se calcula LED por LED.

*Ejemplo: El último bloque de casi todos los blueprints: pone tu color en los LED elegidos.*

- **Entradas**: Activo (sí o no), Color (un color), Opacidad (un número)
- **Salidas**: –

### Animar

Reproduce una animación mientras «Activo» sea verdadero.

*Ejemplo: Una rotación en el anillo mientras carga el motor cuántico.*

- **Entradas**: Activo (sí o no), Color 1 (un color), Color 2 (un color), Color 3 (un color), Velocidad (un número), Valor seguido (un número), Opacidad (un número)
- **Salidas**: –

### Reproducir una vez

Lanza una animación durante el tiempo indicado y luego «Terminado».

*Ejemplo: Un destello breve con cada impacto, y luego nada.*

- **Entradas**: Acción, Detener (acción), Segundos (un número), Color 1 (un color), Color 2 (un color), Color 3 (un color), Velocidad (un número), Valor seguido (un número), Opacidad (un número)
- **Salidas**: Terminado (acción), En curso (sí o no)

**Varios**: Nota

### Nota

Unas palabras para orientarte. Sin efecto.

*Ejemplo: Explicar tu montaje a quienes abran tu archivo .led.*

## Las otras páginas

- **Animaciones**: Elige una base en «Nueva animación…», toma un color y pinta los LED. Cada paso tiene su duración; «Fundido» pasa con suavidad al siguiente.
- **Fabricantes**: Haz clic en una marca para ver y cambiar sus colores. «Automático, según la nave» sigue la nave que pilotas.
- **Prueba**: Sube a bordo, enciende y activa lo que quieras. «Reproducir una escena completa» lo encadena todo, del despegue a la explosión.
- **Joysticks**: «Devolver a estado de fábrica» devuelve los LED a Thrustmaster sin perder tus ajustes. «Joystick único» (beta, Linux) conserva tus controles cuando cambias de puerto USB.
- **Ajustes**: Pega la frase secreta del juego (Options, Comms, FOIP, VR) y enseña a Starled tu gatillo y tu botón de autodestrucción con «Aprender».

## Compartir y solucionar problemas

- **Compartir un blueprint**: «Mis blueprints ▾», luego «Compartir»: obtienes un archivo .led. Para abrir uno, usa «Importar» o suéltalo en el plano.
- **Los LED no siguen al juego**: Mira el estado en la parte superior de la ventana. Si no hay conexión, copia de nuevo la frase secreta del juego en «Ajustes».
- **Un bloque no hace nada**: Inicia «Probar en continuo» y mira los valores en los bloques. Selecciona un bloque del juego para imponerle un valor.
- **Un efecto queda oculto**: Otro tiene una prioridad más alta en los mismos LED. Sube la suya, o marca «Ver solo este blueprint» para comprobarlo.
- **Starled ha fallado**: Reinicia lo que se detuvo y te dice qué era. «Copiar el informe», en «Ajustes», prepara un texto para enviar con tu pregunta.
