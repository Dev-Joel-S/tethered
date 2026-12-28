<h1 align="center">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="logo/tethered_hell.svg">
<img src="logo/tethered_dunkel.svg" alt="Tethered" width="453">
</picture>
</h1>

Ein atmosphärisches 2D-Pixel-Spiel in Seitenansicht. Jemand folgt seiner Katze in den Wald, und
der Heimweg wird länger als gedacht.

| | |
|---|---|
| ![Wald im Nebel, jemand läuft über einen Stamm, der über einer Schlucht liegt](doku/wald.png) | ![Offene Hütte mit gedecktem Tisch, die Lampe brennt noch](doku/verfall.png) |
| ![Verlassene Häuser mit zerbrochenen Fenstern, davor ein Autowrack](doku/haeuser.png) | ![Abend in der Stadt, die Hauptperson steht am Obststand, von den Leuten führen rote Fäden nach oben](doku/stadt.png) |
| ![Nacht, neben einem lila Haus brennt eine Laterne, dahinter stehen Kräne](doku/neubau.png) | ![Morgen auf einer Wiese, die Sonne steht über den Hügeln](doku/morgen.png) |
| ![Mittag, ein helles Pferd steht vor jemandem und senkt den Kopf](doku/land.png) | ![Abend am See, jemand sitzt mit dem Rücken zu uns auf einem Stein](doku/see.png) |

Das hier ist der spielbare Anfang, gut zwölf Minuten am Stück und länger, wenn man sich Zeit
lässt. Was es mit den Fäden auf sich hat, sagt das Spiel nicht. Diese Seite auch nicht.

Grafik und Sounds sind noch Platzhalter und lassen sich Datei für Datei austauschen.

## Spielen

### Als AppImage

Eine Datei, nichts zu installieren. Sie läuft auch auf NixOS, dort ohne `appimage-run`:

```bash
chmod +x Tethered-x86_64.AppImage
./Tethered-x86_64.AppImage
```

`werkzeuge/appimage.sh` baut sie, mehr dazu steht in [PROJEKT.md](PROJEKT.md#appimage).

### Aus Godot

Du brauchst [Godot 4.7](https://godotengine.org/download) in der Standard-Version, ohne .NET.

```bash
git clone -b claude/exciting-goldberg-hatkxs https://github.com/Dev-Joel-S/tethered.git
```

Danach `project.godot` in Godot öffnen und F5 drücken. Das Spiel ist für Linux und Windows
gedacht, getestet wird es auf einem Laptop mit Intel Core Ultra 7 (Lunar Lake) und NixOS. Es ist in
Rust geschrieben, der fertig gebaute Code liegt in `bin/`. Rust brauchst du nur, wenn du ihn ändern
willst.

Für ein eigenständiges Programm gibt es in Godot unter „Projekt > Exportieren“ fertige
Einstellungen für beide Systeme.

## Steuerung

| | Tastatur | Gamepad |
|---|---|---|
| Laufen | A und D oder ← und → | linker Stick, Steuerkreuz |
| Springen | Leertaste | A |
| Ducken | S oder ↓ | nach unten |
| Hochziehen, Leiter, Greifen, Werfen, Verstecken, Treppe, Hinsetzen | W, ↑ oder E | nach oben oder X |
| Antwort wählen | W und S oder ↑ und ↓ | nach oben, nach unten |
| Antwort bestätigen | E, Enter oder Leertaste | A |
| Pause | Esc | Start |
| Vollbild | F11 | |

Was er in der Hand hat, wirft er mit derselben Taste, geduckt legt er es nur hin. In dunklen Türen kann er
sich verstecken. Rennen geht später von selbst, wenn er eine Weile in dieselbe Richtung läuft.

Es gibt keinen Tod und kaum Zeitdruck. Die meisten Stellen kann man sich in Ruhe anschauen, bevor man etwas tut.

In Gesprächen gibt es kein Zeitlimit. Man kann dabei weiterlaufen, und Schweigen ist auch eine
Antwort.

## Mitbauen

- Alle Texte liegen als JSON in `daten/dialoge/`, die Farben jedes Gebiets in `daten/farben/`.
- Eine neue Grafik oder ein neuer Sound kommt unter gleichem Namen in `assets/`.
- Startet man aus Godot, springen die Tasten 1 bis 9, 0, ß und ´ direkt zu den einzelnen Stellen.
- Der Code steckt in `rust/src/`. `werkzeuge/bauen.sh` baut ihn neu, was dafür installiert sein
  muss, steht in [PROJEKT.md](PROJEKT.md#code-ändern-und-bauen).

Nach Änderungen lohnen sich die Prüfungen. Die erste testet Eingaben, Faden und Dialoge, in der
zweiten spielt ein Bot alles einmal durch:

```bash
godot --headless --path . --fixed-fps 60 res://tests/pruefung.tscn
godot --headless --path . --fixed-fps 60 res://tests/durchlauf.tscn -- --start=wald --bis=ende
```

Mehr steht in [PROJEKT.md](PROJEKT.md) (Konzept, Aufbau, Austauschen, **verrät die ganze
Geschichte**), in [OFFEN.md](OFFEN.md) (was noch zu entscheiden ist, zurzeit nichts) und in
[LESESTOFF.md](LESESTOFF.md) (Texte, die zum Spiel passen, verrät ebenfalls alles).
