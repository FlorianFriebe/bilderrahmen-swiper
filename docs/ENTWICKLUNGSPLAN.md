# Entwicklungsplan: zwei getrennte Programme

Stand: 22.12.2026, ausgehend von Version 3.21.0.

Aus dem Bilderrahmen-Swiper werden zwei eigenständige Programme:

- **Programm 1 – Sortieren:** Fotos aussuchen, ins Format zuschneiden, auf den Rahmen bringen.
- **Programm 2 – Collage:** Collagen planen, anordnen und drucken.

**Zuerst wird nur aufgenommen und dokumentiert.** Danach entscheidet der Besitzer das Design. Erst dann
wird der Bau im Einzelnen geplant und begonnen.

## 1. Was entschieden ist

| Punkt | Entscheidung |
|---|---|
| Aufteilung | Zwei Programme mit sauber getrennten Funktionen, zwei Downloads |
| Projekte | Zwei neue GitHub-Projekte, das heutige bleibt als Archiv |
| Technik | Beide vollständig in Rust |
| Reihenfolge | Sortieren wird zuerst gestaltet und gebaut |
| Collage bis dahin | Wird gleich ein eigenes Programm: Sie erscheint zusammen mit dem neuen Sortierprogramm, zunächst im heutigen Aussehen |
| Übergabe | Knopf in beiden: „In Collage öffnen“ und „Fotos aussuchen“ |
| Funktionen | Es fällt nichts weg |
| Zielgruppe | Fremde Nutzer: Start, Hilfe und Fehlertexte funktionieren ohne Erklärung |
| Bedienung | Die App führt zum nächsten Schritt, freies Springen bleibt möglich |
| Stil | „Studio“: ruhig, flach, neutral. Wichtige Knöpfe tragen Text |
| Heutige App | Keine Version 3.22 vorab, bekannte Fehler werden im neuen Programm gelöst |
| GitHub-Issues | Vorerst keine |

Unverändert gilt: Originale werden nie verändert, alles lässt sich rückgängig machen, Fotos verlassen
den PC nicht.

## 2. Ausgangslage

- Rund 31 000 Zeilen Rust, davon etwa 10 500 für die Collage.
- Der Kern (Bildverarbeitung, Ordner, Rückgängig, Weitermachen) kommt fast ohne Oberfläche aus. Nur
  `workers.rs`, `system.rs` und `dupes.rs` hängen an egui.
- Eng verbunden sind beide Teile im gemeinsamen Zustand `SwiperApp`, in den Einstellungen und beim
  Aussuchen für eine Collage.

## 3. Etappen

Jede Etappe hat ein prüfbares Ende. Ist es nicht erreicht, beginnt die nächste nicht.

### Etappe 1 – Aufnehmen und dokumentieren (jetzt)

Für jedes Programm entsteht eine Bestandsaufnahme:
- **Funktionen:** was sie tun und wie man sie auslöst, mit Knopf, Taste und Maus
- **Einstellungen:** Name, Auswahl, Voreinstellung, Wirkung
- **Anordnung:** was heute in welcher Ansicht an welcher Stelle sitzt
- **Umsetzung:** wie es gelöst ist und in welcher Datei
- **Auffälligkeiten:** bekannte Fehler und Folgen, die der Neubau vermeiden soll

Dazu eine Zuordnung: Was gehört zu Programm 1, was zu Programm 2, was brauchen beide? Getrennt wird
hier auf dem Papier, am Programm ändert sich nichts.

**Fertig, wenn** jede Funktion und jede Einstellung der App in genau einer Zuordnung steht.

### Etappe 2 – Design entscheiden (Besitzer)

- Grundlage ist die Bestandsaufnahme: Der Besitzer entscheidet anhand der Funktionen und Einstellungen.
- Das Ergebnis wird eine verbindliche Design-Datei.

**Fertig, wenn** der Besitzer das Design des Sortierprogramms freigegeben hat.

### Etappe 3 – Bau planen

- Aufbau der beiden neuen Projekte und Reihenfolge der Ansichten
- Offene Fragen aus Abschnitt 4
- Prüfungen: Abläufe, Geschwindigkeit, kleine und große Fenster

**Fertig, wenn** der Besitzer den Bauplan freigegeben hat.

### Etappe 4 – Bauen, erproben, veröffentlichen

- Sortierprogramm neu bauen, Collage als eigenes Programm herauslösen
- Erprobung mit Personen, die das Programm nicht kennen
- Danach wird die Collage nach demselben Ablauf neu gestaltet

Die Einzelheiten legt Etappe 3 fest.

## 4. Offene Fragen für den Bauplan

- **Gemeinsamer Code:** Beide Programme brauchen Bildverarbeitung, Rückgängig und Updates. Bei zwei
  Projekten liegt er entweder doppelt vor oder in einem dritten, gemeinsamen Baustein.
- **Bisheriger Stand:** Übernimmt das neue Programm Fortschritt, Formate, Stile und Tasten? Dokumentiert
  wird beides, entschieden wird nach dem Design.
- **Namen** der beiden Programme und Projekte.

## 5. Risiken

| Risiko | Gegenmittel |
|---|---|
| Installierte 3.x sucht Updates nur im heutigen Projekt unter `Bilderrahmen-Swiper.exe` und findet neue Projekte nicht von selbst. | Das heutige Projekt bleibt erreichbar und weist auf die beiden neuen Programme hin. |
| Funktionen gehen beim Neubau verloren. | Die Bestandsaufnahme ist die Abnahme. |
| Eine Korrektur landet nur in einem der beiden Programme. | Umgang mit gemeinsamem Code vor dem Bau festlegen. |
| Das Blättern wird langsamer. | Vor dem Bau die heutige App messen, die Werte gelten als Grenze. |

## 6. Arbeitsweise

- Vor der Freigabe des Designs wird nichts gebaut.
- Auf `main` kommt nur, was der Besitzer freigegeben hat.
- Nach jeder Etappe: was ist fertig, was fehlt, was muss entschieden werden.

## 7. Funktionen des Sortierprogramms

Alle bleiben erhalten. Einzelheiten stehen später in der Bestandsaufnahme (Etappe 1). Diese Liste ist zugleich die Abnahme beim Bauen.

**Ordner und Durchgang**
- [ ] Ordner hinzufügen durch Ziehen oder Auswählen, mehrere zugleich, mit Unterordnern
- [ ] Fotos eines Ordners vorab groß ansehen
- [ ] Ordner-Menü: Exportieren, Aussortierte nochmal zeigen, Ganz von vorn, Aus der Liste entfernen
- [ ] Zeitraum: alle, ein Jahr, eigener Zeitraum
- [ ] Bilder-Ziel mit eigener Menge
- [ ] Ablauf: 1 Durchgang oder 2 Durchgänge mit Feinschliff
- [ ] Weitermachen: mehrere offene Auswahlen, umbenennen, entfernen

**Aussuchen**
- [ ] Behalten und Weg mit Knopf, Taste und Wischen
- [ ] Rückgängig, auch nach einem Neustart
- [ ] Bilderband mit Stand je Foto, schon entschiedene Fotos ansehen und neu entscheiden
- [ ] Wechsel zwischen den Ordnern der Auswahl
- [ ] Serien vergleichen, doppelte Fotos erkennen
- [ ] Abschluss mit Zahlen, Dauer und nächstem Ordner

**Bearbeiten**
- [ ] Quer, Hochkant, Ganz; Zuschnitt verschieben, Größe ändern, zoomen, zurücksetzen
- [ ] Schlauer Ausschnitt
- [ ] Rand bei Ganz: unscharfes Foto mit Stärke, Fotofarbe, Schwarz, Weiß, als Standard
- [ ] Drehen in beide Richtungen
- [ ] Begradigen: Regler, Vorschlag, Linie am Horizont
- [ ] Licht: automatisch, Helligkeit, Kontrast
- [ ] Sieben Einstellungen der Hilfslinien, drehen und spiegeln
- [ ] Text: Datum, Ort je Ordner, Notiz je Bild, Datumsformat
- [ ] Stil-Editor: mitgelieferte und eigene Stile, Export, Import, Stil nur für einen Ordner

**Fertige Bilder**
- [ ] Galerie mit Alle, Quer, Hochkant; mehrere markieren; groß ansehen
- [ ] Nachbearbeiten mit gleichem Dateinamen
- [ ] Entfernen mit Papierkorb für 14 Tage
- [ ] Exportieren in einen Ordner
- [ ] Diashow mit Dauer, Übergang, Reihenfolge, Auswahl, Datum, Vollbild
- [ ] Stick oder SD-Karte abgleichen, Platz anzeigen, Reihenfolge, Aufräumen

**Rahmen und Programm**
- [ ] Mehrere Formate mit eigenem Zielordner, Geräteliste, eigene Auflösung, größte Dateigröße
- [ ] Farbthemen, Schriftgröße, Vollbild, Tasten ändern, Kürzel-Übersicht
- [ ] Einführung, Verknüpfungen, Update mit Prüfung, Problem melden, Protokoll
- [ ] JPG, PNG, WebP, BMP, TIFF, GIF und HEIC; geänderter Laufwerksbuchstabe; zweite Sicherung des Fortschritts
