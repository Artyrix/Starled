<!-- docs/faire-guide.mjs -->
# Starled: Anleitung

[Français](guide.fr.md) · [English](guide.md) · **Deutsch** · [Español](guide.es.md)

## Starled entdecken

Starled liest, was Star Citizen über dein Schiff meldet, und wählt die Farbe der 20 LEDs jedes Joysticks. Es drückt nie etwas für dich, und nichts verlässt deinen PC.

- **Effekte**: Eine einfache Regel: Wenn dies passiert, spiel jene Animation auf diesen LEDs. Rund 70 sind fertig.
- **Blueprints**: Deine eigene Logik aus Blöcken, die mit Drähten verbunden sind. Für alles, was ein einfacher Effekt nicht kann.
- **Presets**: Fertige Stimmungen: Drehe den Wahlschalter der Basis, um zwischen ihnen zu wechseln.
- **Animationen**: Deine Animationen, Schritt für Schritt und LED für LED gemalt.
- **Hersteller**: Die Farben jeder Schiffsmarke. Sie wechseln von selbst, wenn du das Schiff wechselst.
- **Test**: Ein simuliertes Schiff, um alles ohne das Spiel zu testen.
- **Joysticks**: Der Zustand deiner Joysticks, die Werksbeleuchtung und der einzelne Joystick.
- **Einstellungen**: Die Verbindung zum Spiel, beobachtete Tasten, Helligkeit, Sprache und Protokoll.

Jede Änderung wirkt sofort auf deine echten Joysticks und wird von selbst gespeichert. „Rückgängig“ macht sie rückgängig.

## Dein erster Effekt

![](captures/guide-effect-en.jpg)

Das Ziel: ein roter Blitz auf dem Ring, wenn deine Hülle getroffen wird. Das dauert zwei Minuten.

1. Öffne „Effekte“ und klicke unter der Liste auf „Neuer Effekt“. Gib ihm einen Namen.
2. „Wann“: Wähle „Hülle getroffen“. Ein Ereignis passiert einmal, ein Zustand dauert an, solange er wahr ist.
3. „Animation“: Wähle „Blitz“.
4. „LED“: Doppelklicke auf „Ring“, um nur ihn zu behalten. Ein einfacher Klick fügt eine Gruppe hinzu oder entfernt sie, und die acht Tasten lassen sich einzeln wählen.
5. „Farben“: Nimm ein festes Rot. Eine Herstellerfarbe würde dagegen deinem Schiff folgen.
6. Klicke auf „Dauertest“ und verschiebe „Tempo“ und „Dauer“: Deine Joysticks folgen sofort.
7. „Priorität“: Wenn zwei Effekte dieselbe LED wollen, gewinnt der höhere Wert.

Lust auf mehr? „Anpassen“ verwandelt die Animation in Schritte, die du neu bemalen kannst.

## Dein erster Blueprint

![](captures/guide-blueprint-en.jpg)

Das Ziel: Wenn du feuerst, pulsiert die Daumen-LED des rechten Joysticks von Beige nach Orange.

1. Öffne in „Blueprints“ das Menü „Meine Blueprints ▾“, dann „Neuer Blueprint…“ und „Leer“.
2. Rechtsklick auf die Fläche: Füge „Spielzustand“ hinzu und wähle „Waffen feuern“. Er ist wahr, solange du feuerst.
3. Füge „Leuchten“ hinzu. Doppelklicke bei „LED“ auf „Oben (Daumen)“. Wähle bei „Stick“ „Rechts“.
4. Zieh einen Draht vom roten Anschluss von „Spielzustand“ zu „Aktiv“. Der Daumen leuchtet schon, wenn du feuerst.
5. Füge „Mischen“ hinzu, mit Beige in A und Orange in B. Verbinde es mit „Farbe“ im Block „Leuchten“.
6. Füge „Welle“ hinzu, Form „Steigt und fällt ab“, „Mal pro Sekunde“ auf 10. Verbinde sie mit „Anteil“: Die Farbe pulsiert zehnmal pro Sekunde.
7. Klicke auf „Dauertest“, um es ohne Spiel zu sehen. Bring Starled für das Spiel zuerst deinen Abzug bei: „Einstellungen“, Zeile „Feuern“.
8. Füge zum Schluss „Variable“ von 1 bis 15 hinzu und schließ sie an „Mal pro Sekunde“ an: Ihr Regler bestimmt das Tempo.

## Bedingungen: wenn, dann, sonst

Eine Bedingung schränkt ein, was passiert: Ich drücke diese Taste, während eine Warnung läuft, also tu etwas anderes. Es gibt zwei Wege.

1. Klicke in einem Effekt in der Zeile „Nur wenn“ auf „+ Bedingung“.
2. Wähle eine gehaltene Taste, einen laufenden Effekt oder einen Spielzustand. Bis zu vier Bedingungen, alle müssen wahr sein.
3. Klicke auf eine Bedingung, um das Gegenteil zu verlangen: Sie wird rot und beginnt mit Nicht.
4. Um nur auf eine Taste zu reagieren, stell „Wann“ auf „Immer“ und füge die Taste als Bedingung hinzu.

Bei einem Ereignis zählen die Bedingungen in dem Moment, in dem es eintritt. Bei einem Zustand zählen sie die ganze Zeit.

Für ein Sonst nimmst du einen Blueprint: „Joystick-Taste“ startet die Aktion, „Laufender Effekt“ liefert die Bedingung und „Wenn… sonst“ wählt, wie es weitergeht.

## Achsen, Rasten und Presets

Alles, was sich an deinen Joysticks bewegt, kann die LEDs steuern: Stick, Schieberegler, Coolie-Hat, Wahlschalter und Rad.

1. Eine Stimmung je Raste: Klicke unter „Presets“ auf „Neues Preset“, dann auf „Lernen“ und drehe den Wahlschalter der Basis.
2. Hake an, was dieses Preset einschaltet, und stelle seine Helligkeit ein. Wiederhole das für die anderen Rasten.
3. Das Rad drückt dagegen je Raste einmal. Lerne es unten links an: Es wechselt zum nächsten oder vorigen Preset.
4. In einem Blueprint gibt „Joystick-Achse“ eine Position von 0 bis 1 aus. Verbinde sie mit einer Deckkraft, einer Farbe oder einem Tempo.
5. „Drehwahlschalter“, verbunden mit „Farbe aus einer Liste“, ergibt eine Farbe je Raste.
6. Füge für das Rad zwei Blöcke „Joystick-Taste“ hinzu und verbinde sie mit „Weiter“ und „Zurück“ von „Liste durchlaufen“.

Beim Start liest Starled die Stellung des Wahlschalters: Das richtige Preset wird von selbst gesetzt.

## Drähte und Bedienung

Ein Blueprint liest sich von links nach rechts: was passiert, was du daraus machst, dann die LEDs. Ein Anschluss passt nur zu einem der gleichen Art.

- **Aktion**: Weiß. Ein Impuls in einem bestimmten Moment: Tu es jetzt.
- **Ja oder nein**: Rot. Wahr oder falsch, in jedem Moment.
- **Eine Zahl**: Grün. Oft von 0 bis 1: 0 = leer oder aus, 1 = voll.
- **Eine Farbe**: Gelb. Fest oder die des Herstellers deines Schiffs.

Rot und Grün passen zusammen: Wahr ist 1, falsch ist 0, und eine Zahl über 0,5 gilt als wahr. Ein Eingang ohne Draht behält den Wert, der im Block steht.

- **Verbinden**: Zieh von einem Anschluss zum anderen. Lass im Leeren los: Starled bietet passende Blöcke an.
- **Draht trennen**: Alt + Klick auf den Draht.
- **Bewegen**: Rechte Maustaste oder Leertaste halten. Mausrad zum Zoomen, F zeigt alles.
- **Blöcke kopieren**: Zieh einen Rahmen darum, dann Ctrl+C und Ctrl+V oder Ctrl+D zum Duplizieren.
- **Joysticks vergrößern**: Zieh am linken Rand ihres Bereichs. Ein Doppelklick darauf stellt die Ausgangsgröße wieder her.

## Alle Blöcke

**Ereignisse**: Spielereignis, Zustandswechsel, Bedingung kippt, Alle…, Beim Start

### Spielereignis

Startet einmal, sobald das Spiel das Ereignis meldet.

*Beispiel: Ein weißer Blitz bei jedem Schildtreffer.*

- **Eingänge**: –
- **Ausgänge**: Aktion

### Zustandswechsel

Startet, wenn ein Spielzustand beginnt, und wieder, wenn er endet.

*Beispiel: Eine Animation, wenn der Boost beginnt, eine andere, wenn er endet.*

- **Eingänge**: –
- **Ausgänge**: Beginnt (aktion), Endet (aktion)

### Bedingung kippt

Startet, sobald die Bedingung wahr oder wieder falsch wird.

*Beispiel: Nur einmal warnen, wenn die Hülle unter 30 % fällt.*

- **Eingänge**: Bedingung (ja oder nein)
- **Ausgänge**: Wird wahr (aktion), Wird falsch (aktion)

### Alle…

Startet in festem Abstand, solange „Aktiv“ wahr ist.

*Beispiel: Alle zwei Sekunden ein Blitz, solange eine Rakete anfliegt.*

- **Eingänge**: Aktiv (ja oder nein), Sekunden (eine zahl)
- **Ausgänge**: Aktion

### Beim Start

Startet einmal, wenn der Blueprint losläuft.

*Beispiel: Einem Zähler seinen Startwert geben.*

- **Eingänge**: –
- **Ausgänge**: Aktion

**Joystick**: Joystick-Taste, Joystick-Achse, Coolie-Hat, Drehwahlschalter

### Joystick-Taste

Klicke auf Lernen und drücke dann die gewünschte Taste. Das Programm beobachtet sie nur, es drückt nie für dich.

*Beispiel: Die Cockpit-Stimmung mit einer freien Joystick-Taste wechseln.*

- **Eingänge**: –
- **Ausgänge**: Gedrückt (aktion), Losgelassen (aktion), Gehalten (ja oder nein)

### Joystick-Achse

Stick, Drehung, Schieberegler … Klicke auf Lernen und bewege ihn. „Position“ geht von 0 bis 1, „Ab Mitte“ von −1 bis 1.

*Beispiel: Der Schieberegler der Basis regelt die Helligkeit des Rings.*

- **Eingänge**: Totzone (eine zahl)
- **Ausgänge**: Position (eine zahl), Ab Mitte (eine zahl)

### Coolie-Hat

Der rechte Hat am Griff (40): eine Aktion je Richtung und eine Bedingung, solange sie gehalten wird. Der linke (30) sendet Tasten: Nimm dafür „Joystick-Taste“.

*Beispiel: Das Licht geht zu der Seite, in die du den Hat drückst.*

- **Eingänge**: –
- **Ausgänge**: Oben (aktion), Rechts (aktion), Unten (aktion), Links (aktion), Oben gehalten (ja oder nein), Rechts gehalten (ja oder nein), Unten gehalten (ja oder nein), Links gehalten (ja oder nein)

### Drehwahlschalter

Der Wahlschalter an der Basis (Tasten 20 bis 23). Gibt seine Stellung von 1 bis 4 aus, auch wenn er seit dem Start nicht bewegt wurde.

*Beispiel: Eine andere Ringfarbe auf jeder Raste.*

- **Eingänge**: –
- **Ausgänge**: Ändert sich (aktion), Raste (eine zahl)

**Spiel**: Spielzustand, Laufender Effekt, Spielwert, Messwert, Hersteller, Schiffsname

### Spielzustand

Wahr, solange der Zustand andauert.

*Beispiel: Den Ring leuchten lassen, solange du am Steuer sitzt.*

- **Eingänge**: –
- **Ausgänge**: Ja oder nein

### Laufender Effekt

Wahr, solange ein Effekt oder ein anderer Blueprint läuft. „Verzögerung“ hält es nach dem Ende noch ein paar Sekunden wahr.

*Beispiel: Eine Taste, die bei Raketenwarnung eine Explosion abspielt und sonst nur einen Blitz.*

- **Eingänge**: Verzögerung (eine zahl)
- **Ausgänge**: Beginnt (aktion), Endet (aktion), Ja oder nein

### Spielwert

Von 0 bis 1: 1 = voll. „Bekannt“ ist falsch, wenn das Schiff diesen Wert nicht liefert.

*Beispiel: Den Ring röter werden lassen, je weiter der Schild sinkt.*

- **Eingänge**: –
- **Ausgänge**: Eine Zahl, Bekannt (ja oder nein)

### Messwert

Herzschläge pro Sekunde oder geschätzte Schüsse pro Sekunde der Waffe.

*Beispiel: Eine LED im Herzschlag deiner Figur pulsieren lassen.*

- **Eingänge**: –
- **Ausgänge**: Eine Zahl

### Hersteller

Wahr, wenn das Schiff von diesem Hersteller stammt.

*Beispiel: Ein Effekt nur für Drake-Schiffe.*

- **Eingänge**: –
- **Ausgänge**: Ja oder nein

### Schiffsname

Wahr, wenn der Schiffsname diesen Text enthält, zum Beispiel „gladius“.

*Beispiel: Ein Effekt, der nur in deiner Gladius läuft.*

- **Eingänge**: –
- **Ausgänge**: Ja oder nein

**Logik**: Und, Oder, Nicht, Vergleichen, Zahl auswählen, Farbe auswählen

### Und

Wahr, wenn alles wahr ist.

*Beispiel: Nur warnen, wenn du fliegst und der Schild niedrig ist.*

- **Eingänge**: A (ja oder nein), B (ja oder nein), C (ja oder nein)
- **Ausgänge**: Ja oder nein

### Oder

Wahr, wenn mindestens eines wahr ist.

*Beispiel: Dasselbe Rot für eine Rakete oder eine kritische Hülle.*

- **Eingänge**: A (ja oder nein), B (ja oder nein), C (ja oder nein)
- **Ausgänge**: Ja oder nein

### Nicht

Kehrt die Bedingung um.

*Beispiel: Einen Effekt während des Quantenflugs abschalten.*

- **Eingänge**: Ja oder nein
- **Ausgänge**: Ja oder nein

### Vergleichen

Vergleicht zwei Zahlen.

*Beispiel: Erkennen, ob der Schild unter 0,3 liegt.*

- **Eingänge**: A (eine zahl), B (eine zahl)
- **Ausgänge**: Ja oder nein

### Zahl auswählen

Liefert A, wenn die Bedingung wahr ist, sonst B.

*Beispiel: Eine schnelle Welle im Kampf, sonst eine langsame.*

- **Eingänge**: Bedingung (ja oder nein), Wenn wahr (eine zahl), Sonst (eine zahl)
- **Ausgänge**: Eine Zahl

### Farbe auswählen

Liefert A, wenn die Bedingung wahr ist, sonst B.

*Beispiel: Rot, wenn eine Rakete anfliegt, sonst die Farbe des Schiffs.*

- **Eingänge**: Bedingung (ja oder nein), Wenn wahr (eine farbe), Sonst (eine farbe)
- **Ausgänge**: Eine Farbe

**Ablauf**: Wenn… sonst, Sequenz, Warten, Wiederholen, Umschalter, Nicht öfter als, Zufällig, Variable setzen, Zu einer Variable addieren

### Wenn… sonst

Schickt die Aktion je nach Bedingung in die eine oder andere Richtung.

*Beispiel: Bei einem Treffer: oranger Blitz, wenn der Schild hält, sonst rot.*

- **Eingänge**: Aktion, Bedingung (ja oder nein)
- **Ausgänge**: Wahr (aktion), Falsch (aktion)

### Sequenz

Löst die Ausgänge der Reihe nach im selben Augenblick aus.

*Beispiel: Ein Ereignis, das einen Blitz auslöst und einen Zähler um 1 erhöht.*

- **Eingänge**: Aktion
- **Ausgänge**: 1 (aktion), 2 (aktion), 3 (aktion), 4 (aktion)

### Warten

Lässt Zeit vergehen, bevor es weitergeht. Eine Aktion während des Wartens wird ignoriert.

*Beispiel: Den Ring eine halbe Sekunde nach dem Logo leuchten lassen.*

- **Eingänge**: Aktion, Sekunden (eine zahl)
- **Ausgänge**: Aktion

### Wiederholen

Löst „Jedes Mal“ mehrmals aus, dann „Fertig“.

*Beispiel: Drei Blitze hintereinander, wenn eine Rakete auf dich abgefeuert wird.*

- **Eingänge**: Aktion, Anzahl (eine zahl), Sekunden dazwischen (eine zahl)
- **Ausgänge**: Jedes Mal (aktion), Fertig (aktion), Nummer (eine zahl)

### Umschalter

Einmal A, einmal B. „Auf A“ merkt sich die Stellung.

*Beispiel: Dieselbe Taste schaltet eine Stimmung ein und wieder aus.*

- **Eingänge**: Aktion
- **Ausgänge**: A (aktion), B (aktion), Auf A (ja oder nein)

### Nicht öfter als

Lässt eine Aktion durch und blockiert die nächsten für die angegebene Zeit.

*Beispiel: Verhindern, dass zehn Treffer pro Sekunde zehn Animationen starten.*

- **Eingänge**: Aktion, Sekunden (eine zahl)
- **Ausgänge**: Aktion

### Zufällig

Geht per Zufall über A oder B hinaus.

*Beispiel: Zwei verschiedene Blitze ohne vorhersehbare Reihenfolge mischen.*

- **Eingänge**: Aktion, Chance für A (eine zahl)
- **Ausgänge**: A (aktion), B (aktion)

### Variable setzen

Merkt sich eine Zahl unter einem Namen.

*Beispiel: Einen Trefferzähler beim Start auf null setzen.*

- **Eingänge**: Aktion, Wert (eine zahl)
- **Ausgänge**: Aktion

### Zu einer Variable addieren

Addiert (oder zieht ab, wenn negativ) und bleibt zwischen den beiden Grenzen.

*Beispiel: Die erlittenen Treffer zählen, bis 5.*

- **Eingänge**: Aktion, Addieren (eine zahl), Minimum (eine zahl), Maximum (eine zahl)
- **Ausgänge**: Aktion

**Listen**: Liste durchlaufen, Weiche, Zahl aus einer Liste, Farbe aus einer Liste, Zu einer Liste hinzufügen, Aus einer Liste entfernen, Liste lesen

### Liste durchlaufen

Für ein Rad, das je Raste einmal drückt: merkt sich, wo du bist, von 1 bis zur Anzahl der Plätze.

*Beispiel: Mit dem Rad durch deine Lieblingsfarben blättern.*

- **Eingänge**: Weiter (aktion), Zurück (aktion), Zurück auf 1 (aktion), Anzahl Plätze (eine zahl)
- **Ausgänge**: Ändert sich (aktion), Platz (eine zahl)

### Weiche

Schickt die Aktion an den Ausgang mit dieser Nummer.

*Beispiel: Eine andere Animation für jede Raste des Wahlschalters.*

- **Eingänge**: Aktion, Platz (eine zahl)
- **Ausgänge**: 1 (aktion), 2 (aktion), 3 (aktion), 4 (aktion), 5 (aktion), 6 (aktion), 7 (aktion), 8 (aktion)

### Zahl aus einer Liste

Gibt die Zahl auf diesem Platz aus.

*Beispiel: Langsam, mittel, schnell: ein Wellentempo je Raste.*

- **Eingänge**: Platz (eine zahl), 1 (eine zahl), 2 (eine zahl), 3 (eine zahl), 4 (eine zahl), 5 (eine zahl), 6 (eine zahl), 7 (eine zahl), 8 (eine zahl)
- **Ausgänge**: Eine Zahl

### Farbe aus einer Liste

Gibt die Farbe auf diesem Platz aus.

*Beispiel: Blau im Reiseflug, Rot im Kampf, Grün beim Bergbau.*

- **Eingänge**: Platz (eine zahl), 1 (eine farbe), 2 (eine farbe), 3 (eine farbe), 4 (eine farbe), 5 (eine farbe), 6 (eine farbe), 7 (eine farbe), 8 (eine farbe)
- **Ausgänge**: Eine Farbe

### Zu einer Liste hinzufügen

Legt eine Zahl in einer wachsenden Liste ab, bis zu 200 Zahlen.

*Beispiel: Sich nacheinander berührte LEDs merken.*

- **Eingänge**: Aktion, Zahl (eine zahl)
- **Ausgänge**: Aktion

### Aus einer Liste entfernen

Nimmt eine Zahl aus der Liste oder leert sie. „Entfernt“ behält die zuletzt entnommene Zahl.

*Beispiel: Den ältesten der letzten fünf Treffer vergessen.*

- **Eingänge**: Aktion
- **Ausgänge**: Aktion, Entfernt (eine zahl)

### Liste lesen

Die Zahl auf diesem Platz, wie viele es sind und ob die Liste die gesuchte Zahl enthält.

*Beispiel: Nur die LEDs einschalten, deren Nummer in der Liste steht.*

- **Eingänge**: Platz (eine zahl), Gesuchte Zahl (eine zahl)
- **Ausgänge**: Zahl (eine zahl), Anzahl (eine zahl), Enthält (ja oder nein)

**Zahlen**: Variable, Rechnung, Funktion, Skala ändern, Glätten

### Variable

Eine gespeicherte Zahl. Stell sie mit dem Regler ein oder schließ einen Draht an „Wert“ an, damit sie einem Ergebnis folgt.

*Beispiel: Ein Regler für das Tempo einer Welle oder der Trefferzähler auf dem Ring.*

- **Eingänge**: Wert (eine zahl)
- **Ausgänge**: Eine Zahl

### Rechnung

Rechenoperation mit zwei Zahlen.

*Beispiel: Zwei Wellen multiplizieren, um unregelmäßig zu pulsieren.*

- **Eingänge**: A (eine zahl), B (eine zahl)
- **Ausgänge**: Eine Zahl

### Funktion

Wandelt eine Zahl um.

*Beispiel: Mit 1 − x leuchtet eine LED auf, wenn sich eine Anzeige leert.*

- **Eingänge**: Eine Zahl
- **Ausgänge**: Eine Zahl

### Skala ändern

Überträgt eine Zahl von einem Bereich in einen anderen, ohne ihn zu verlassen.

*Beispiel: Aus einem Schild von 0 bis 1 ein Tempo von 5 bis 0,4 machen.*

- **Eingänge**: Zahl (eine zahl), Von (eine zahl), bis (eine zahl), Nach (eine zahl), bis (eine zahl)
- **Ausgänge**: Eine Zahl

### Glätten

Folgt der Zahl mit Verzögerung, statt zu springen.

*Beispiel: Eine Anzeige, die gleitet, statt bei jedem Treffer zu springen.*

- **Eingänge**: Zahl (eine zahl), Sekunden (eine zahl)
- **Ausgänge**: Eine Zahl

**Zeit**: Welle, Flackern, Stoppuhr

### Welle

Pendelt zwischen 0 und 1. Mit dem Versatz läuft die Welle über die LEDs.

*Beispiel: Eine LED atmen lassen oder ein Licht um den Ring schicken.*

- **Eingänge**: Mal pro Sekunde (eine zahl), Versatz (eine zahl)
- **Ausgänge**: Eine Zahl

### Flackern

Zufallszahl zwischen 0 und 1, die sich sanft ändert. Auf jeder LED anders, wenn „Pro LED“ angehakt ist.

*Beispiel: Ein Lagerfeuer oder ein defektes Neonlicht bei schwacher Hülle.*

- **Eingänge**: Mal pro Sekunde (eine zahl)
- **Ausgänge**: Eine Zahl

### Stoppuhr

Sekunden, seit die Bedingung wahr ist, sonst 0.

*Beispiel: Ein Licht, das langsam stärker wird, während du feuerst.*

- **Eingänge**: Bedingung (ja oder nein)
- **Ausgänge**: Eine Zahl

**Farben**: Farbe, Mischen, Regenbogen, Intensität

### Farbe

Feste Farbe oder die des Schiffsherstellers.

*Beispiel: Dieselbe Farbe für mehrere Blöcke.*

- **Eingänge**: –
- **Ausgänge**: Eine Farbe

### Mischen

0 ergibt A, 1 ergibt B, dazwischen eine Mischung.

*Beispiel: Je nach Schild von Blau nach Rot wechseln.*

- **Eingänge**: A (eine farbe), B (eine farbe), Anteil (eine zahl)
- **Ausgänge**: Eine Farbe

### Regenbogen

Erzeugt eine Farbe. Der Farbton durchläuft von 0 bis 1 alle Farben.

*Beispiel: Mit der LED-Position ein Regenbogen auf dem Ring.*

- **Eingänge**: Farbton (eine zahl), Sättigung (eine zahl), Intensität (eine zahl)
- **Ausgänge**: Eine Farbe

### Intensität

Dunkelt eine Farbe ab: 1 = unverändert, 0 = aus.

*Beispiel: Die Farbe des Schiffs behalten, aber stark gedimmt.*

- **Eingänge**: Farbe (eine farbe), Intensität (eine zahl)
- **Ausgänge**: Eine Farbe

**LED**: LED-Position, Leuchten, Animieren, Einmal abspielen

### LED-Position

Wo sich die gerade berechnete LED befindet: Der Effekt kann sich von LED zu LED ändern.

*Beispiel: Mit dem Versatz einer Welle verbunden, kreist das Licht um den Ring.*

- **Eingänge**: –
- **Ausgänge**: Rund um den Ring (eine zahl), Links → rechts (eine zahl), Vorne → Pilot (eine zahl), Abstand zum Griff (eine zahl), Rechter Stick (ja oder nein)

### Leuchten

Färbt die LEDs, solange „Aktiv“ wahr ist. Alles, was hier ankommt, wird LED für LED berechnet.

*Beispiel: Der letzte Block der meisten Blueprints: Er bringt deine Farbe auf die gewählten LEDs.*

- **Eingänge**: Aktiv (ja oder nein), Farbe (eine farbe), Deckkraft (eine zahl)
- **Ausgänge**: –

### Animieren

Spielt eine Animation, solange „Aktiv“ wahr ist.

*Beispiel: Eine Drehung auf dem Ring, solange der Quantenantrieb lädt.*

- **Eingänge**: Aktiv (ja oder nein), Farbe 1 (eine farbe), Farbe 2 (eine farbe), Farbe 3 (eine farbe), Tempo (eine zahl), Verfolgter Wert (eine zahl), Deckkraft (eine zahl)
- **Ausgänge**: –

### Einmal abspielen

Spielt eine Animation für die angegebene Dauer, dann „Fertig“.

*Beispiel: Ein kurzer Blitz bei jedem Treffer, danach nichts mehr.*

- **Eingänge**: Aktion, Stopp (aktion), Sekunden (eine zahl), Farbe 1 (eine farbe), Farbe 2 (eine farbe), Farbe 3 (eine farbe), Tempo (eine zahl), Verfolgter Wert (eine zahl), Deckkraft (eine zahl)
- **Ausgänge**: Fertig (aktion), Läuft gerade (ja oder nein)

**Sonstiges**: Notiz

### Notiz

Ein Wort zur Orientierung. Ohne Wirkung.

*Beispiel: Deinen Aufbau denen erklären, die deine .led-Datei öffnen.*

## Die anderen Seiten

- **Animationen**: Wähle eine Grundlage in „Neue Animation…“, nimm eine Farbe und bemale die LEDs. Jeder Schritt hat seine Dauer; „Überblenden“ geht sanft in den nächsten über.
- **Hersteller**: Klicke auf eine Marke, um ihre Farben zu sehen und zu ändern. „Automatisch, je nach Schiff“ folgt dem Schiff, das du fliegst.
- **Test**: Steig ein, schalte ein und löse aus, was du willst. „Ganze Szene abspielen“ spielt alles ab, vom Start bis zur Explosion.
- **Joysticks**: „Joysticks auf Werkszustand“ gibt die LEDs an Thrustmaster zurück, ohne deine Einstellungen zu verlieren. „Ein einziger Joystick“ (Beta, Linux) behält deine Belegung, wenn du den USB-Anschluss wechselst.
- **Einstellungen**: Füge die geheime Phrase aus dem Spiel ein (Options, Comms, FOIP, VR) und zeig Starled dann mit „Lernen“ deinen Abzug und deine Selbstzerstörungstaste.

## Teilen und Probleme lösen

- **Einen Blueprint teilen**: „Meine Blueprints ▾“, dann „Teilen“: Du bekommst eine .led-Datei. Zum Öffnen „Importieren“ verwenden oder sie auf die Fläche ziehen.
- **Die LEDs folgen dem Spiel nicht**: Sieh dir den Status oben im Fenster an. Ohne Verbindung kopierst du die geheime Phrase des Spiels neu in die „Einstellungen“.
- **Ein Block macht nichts**: Starte „Dauertest“ und beobachte die Werte an den Blöcken. Wähle einen Spielblock aus, um seinen Wert vorzugeben.
- **Ein Effekt bleibt verborgen**: Ein anderer hat auf denselben LEDs eine höhere Priorität. Erhöhe seine oder aktiviere „Nur diesen Blueprint zeigen“ zum Prüfen.
- **Starled ist abgestürzt**: Es startet neu, was stehen geblieben ist, und sagt dir, was es war. „Bericht kopieren“ in den „Einstellungen“ bereitet einen Text vor, den du mit deiner Frage schicken kannst.
