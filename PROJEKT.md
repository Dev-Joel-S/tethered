# Tethered

Ein atmosphärisches 2D-Pixel-Spiel in Godot 4, geschrieben in Rust.
Der Arbeitstitel war „Roter Faden“. Der Titel ist Englisch, alles andere im Spiel ist Deutsch.

## Konzept

Jeder Mensch hat einen roten Faden am Kopf, der nach oben ins Nichts führt. Darüber
kontrolliert ein Gott alle und schränkt ihre Entscheidungen ein. Der Faden der Hauptperson reißt
bei einem Sturz, und er überlebt. Ab da ist er frei und sieht die Fäden der anderen. Er ist ein
gewöhnlicher Mensch, dem etwas zugestoßen ist, und kein Held. Was hinter allem steckt, steht in
[HINTERGRUND.md](HINTERGRUND.md).

Ein einziger NPC hat ebenfalls keinen Faden: der Verrückte. Er taucht unberechenbar auf,
greift plötzlich alles an und haut wieder ab. Nebenrolle, kein Verbündeter, kein Endgegner.

**Ton und Look**

- Seitenansicht, Stimmung wie Limbo und Inside: Nebel, Silhouetten, Parallax-Ebenen, wenig Licht
- Mysteriös und psychologisch wie Serial Experiments Lain und Matrix, viel Metapher
- Eigene Figuren und Grafiken, nichts aus den Vorbildern

**Regeln, die überall gelten**

- Das Spiel erklärt Faden und Gott nie, auch nicht in Dialogen.
- Keine Musik, keine Kamera und kein Satz stellt die Hauptperson als etwas Besonderes dar.
- Rot gehört nur dem Faden.
- Farben beginnen blass und kühl und werden pro Gebiet lebendiger, nie als Aura um die Hauptperson.
- Keine Tutorial-Texte, keine Anzeigen am Bildschirmrand.

## Ablauf

| # | Gebiet | Was passiert | Farbe |
|---|---|---|---|
| 1 | Hinter dem Haus | Heller Morgen. Die Hauptperson kommt aus der Hintertür und geht der Katze nach, an Wäsche vorbei, durch einen Garten und über eine Wiese bis an den Waldrand. Seinen eigenen Faden sieht man von Anfang an. Andere Menschen sieht man nicht, man hört sie höchstens hinter Hecken und Fenstern. | hell und freundlich |
| 2 | Wald | Die Katze macht die Steuerung vor. Je tiefer er hineingeht, desto blasser wird es. Die Bewegung wird zäher, Nebel zieht auf. Ein Stamm über einer Schlucht bricht hinter ihm. Dreimal hält ihn etwas fest und lässt dann los. | wird blass und kühl |
| 3 | Klippe | Die Katze rennt los und verschwindet im Nebel. Er rennt ihr nach und über die Kante, hängt daran und will sich an einem Ast hochziehen. | blass, kühl |
| 4 | Cutscene | Der Ast bricht. Der Faden dehnt sich, bremst ihn und reißt. Er fällt noch ein paar Meter. | kühl, nur der Faden rot |
| 5 | Aufprall | Er liegt einige Sekunden still, nur Wind, keine Kontrolle. Er wacht verletzt auf, fasst sich an den Kopf, hält das abgerissene Stück und lässt es fallen. Kein Item. | kühl, Nebel weg |
| 6 | Leere | Er humpelt durch völlige Leere. | etwas klarer |
| 7 | Wald im Regen | Ein langes Stück Wald vor dem Viertel. Ein Bach, ein Hochsitz, ein hohler Baum, und unter einer Plane ein verlassenes Lager mit Glut und einem Topf. Er kann Pilze und Kräuter sammeln, das Feuer anpusten, kochen und essen. Am Ende stehen Masten und ein Zaun, und der Regen hört auf. | nasses Grün |
| 8 | Verfallsviertel | Hütten, Wellblech, slumartig. Alles sieht aus, als wären die Leute mitten in etwas verschwunden: gedeckter Tisch, halb aufgehängte Wäsche, ein rauschendes Radio, ein Bus mit laufendem Blinker. Ein loses Kabel schlägt in eine Pfütze. Dahinter lebt ein Rudel aus fünf Hunden. Er kommt über die Dächer, durch zwei Gräben oder unten mit Steinen und Futter vorbei. Abends schlägt weit weg die Glocke, und es wird Nacht. In zwei Hütten kann er schlafen. Er schiebt einen Wagen an eine Mauer und steigt auf den Bus. Der rollt mit ihm los, der Nebel reißt auf, und in der Ferne stehen die Lichter der Stadt. | erstes Ocker |
| 9 | Verlassene Häuser | Leere Fenster. In einem steht kurz der Verrückte, dann rennt er hinter den Häusern vorbei und lauert irgendwo in der Straße, man kann schleichen, sich verstecken oder ihn weglocken. Dahinter stehen drei Häuser offen, und in den leeren Stockwerken jagt ein Tier nach Gehör. Er kommt oben über Bretter, mittendurch oder unten geduckt vorbei, und in einem Haus kann er schlafen. Dann ist die Straße eingebrochen, und der Weg geht durch den Keller und über einen morschen Steg. Danach kommt dreimal dieselbe Straße, bis zu einer Tür. | mehr Grün und Blau |
| 10 | Stadt | Seine Stadt, die fremd wirkt. Hier sieht er zum ersten Mal die Fäden der anderen: Alle tragen deutlich sichtbare Fäden und verhalten sich normal, wenige grüßen ihn kurz. Er kommt zwischen zwei Häusern heraus und kann nach links bis zum Kanal und nach rechts bis unter die Terrasse. Nichts zeigt ihm, wohin. Einer weicht aus, wenn die Hauptperson sagt, woher er kommt. Dreimal stimmt kurz etwas nicht: Alle Fenster gehen zugleich an, alle stehen still, alle gehen im selben Schritt. Vor seinem Haus führt er das erste längere Gespräch, und danach kommt kurz die Katze zu ihm. | klar farbig |
| 11 | Treppe | Am Ende der Straße rollt einem Kind der Ball weg, und es kommt nur ein paar Schritte hinterher. Der alte Mann vom Brunnen steigt die Treppe hoch und dreht immer auf derselben Stufe um. Die Hauptperson geht weiter und kann sich oben auf die Bank setzen. Die Kamera fährt zurück, bis man die Stadt mit allen Fäden sieht. Stille, dann zum ersten Mal der Titel. | klar farbig |
| 12 | Wieder Abend | Er sitzt noch auf der Bank. Es wird Nacht, Morgen und Tag, und dann ist es wieder derselbe Abend. Drückt man eine Taste, steht er auf. Rechts endet die Terrasse nicht mehr. | Nacht und Tag im Zeitraffer |
| 13 | Neubauviertel | Alles ist fertig und frisch gestrichen, und noch nie hat jemand hier gewohnt. Kein Faden. Die Hauptperson hinterlässt Spuren im Staub, schaltet das Licht ein, fährt mit einem Bauaufzug auf den Rohbau und auf der Last am Kran hinüber zum nächsten Dach. Der Verrückte kommt einmal vorbei. Unterwegs wird es Nacht. Wo das Pflaster aufhört, geht die Sonne auf, und man hört nur Vögel. | am kräftigsten |
| 14 | Offenes Land | Hier hat noch nie jemand etwas gebaut. Er geht einen ganzen Tag lang: morgens durch hohes Gras und einen Bach, mittags zu wilden Pferden, dann durch ein Gewitter auf dem Höhenrücken. Abends setzt er sich an einen See, es wird Nacht und wieder Morgen. | am kräftigsten, im Gewitter grau |
| 15 | Sumpf | Hinter dem See liegt ein Boot, und dahinter flaches Wasser im Nebel. Was wie Steine aussieht, sind Tiere, und sie spüren jede Welle. Er watet, geht über morsche Stege, schläft in einer Hütte auf Pfählen, stakt ein Floß durch einen Kanal und trägt eine Planke von Lücke zu Lücke. Unter den Bäumen ist es dunkel, bis die Glühwürmchen anfangen. Über den tiefen See trägt ihn ein altes Tier. Drüben schauen Dächer aus dem Wasser. | tiefes Grün und Türkis |
| 16 | Versunkene Stadt | Dächer, die aus hellem Wasser schauen. Er klettert über sie, taucht durch ein Amt, ein Kino und ein Wasserwerk und holt unter den Decken Luft. Unten kreist ein langer Fisch. In der Markthalle schwimmt er mitten in einem Schwarm an ihm vorbei. Dahinter liegt seine eigene Straße, viel älter und unter Wasser, und das Gitter an der Treppe geht nur mit dem Schlüssel aus dem Zimmer auf. | helles Blau, Licht von unten, nachts leuchtet das Wasser |
| 17 | Gebirge | Oben an der Treppe fängt der Schnee an. Im Wind wird ihm kalt, und er geht langsamer, bis er hinter einem Felsen, in einer Höhle oder an einem Feuer sitzt. Eine Schneekugel füllt eine Spalte. Im Schneesturm kommt er an seinen eigenen Tritten wieder vorbei. Danach geht es durch eine Halle aus Eis, den Ziegen hinterher über schmale Vorsprünge und über den Grat, auf dem ein großer Vogel jagt. | Weiß und kräftiges Blau, abends Gold |
| 18 | Grünes Tal | Nichts jagt hier. Es gibt Obstbäume, einen Bach mit klingenden Steinen, einen riesigen Baum zum Klettern und einen warmen See. Ein Zicklein läuft ihm nach, wenn er ihm aus einer Kuhle hilft. Der Weg nach oben steht offen und führt durch die Wolken. Schläft er stattdessen dreimal hintereinander im Tal, bleibt er dort. | alle Farben |

Das Humpeln heilt nach wenigen Minuten vollständig, ohne Narbe. Ohne Faden und mit heilem Bein rennt er von
selbst los, wenn er eine Weile in dieselbe Richtung läuft.

## Steuerung (Godot Input Map)

| Aktion | Tastatur | Xbox und andere | Nintendo Switch |
|---|---|---|---|
| Laufen | A/D, ←/→ | linker Stick, Steuerkreuz | linker Stick, Steuerkreuz |
| Springen | Leertaste | A | A, B |
| Ducken | S, ↓ | Stick/Kreuz unten | Stick/Kreuz unten |
| Benutzen, Greifen, Werfen, Hochziehen, Leiter, Verstecken, Hinsetzen | E, W, ↑ | X, Stick/Kreuz oben | X, Y, Stick/Kreuz oben |
| Antwort wählen | W/S, ↑/↓ | Stick/Kreuz oben, unten | Stick/Kreuz oben, unten |
| Antwort bestätigen | E, Enter, Leertaste | A | A, B |
| Pause | Esc | Start | Plus, Minus |
| Vollbild | F11 | | |

**E benutzt alles.** Dafür gibt es keine eigene Aktion, E gehört zu `hochziehen`. Was davor steht, entscheidet, was
passiert. Text steht nirgends, die Dinge fallen von selbst auf: Glut glimmt, der Deckel klappert.

Im Wald macht die Katze alles vor: über eine Wurzel springen, unter einem Stamm
durchschlüpfen, sich an einer Kante hochziehen. Solange Antworten offen sind, springt und
duckt sich die Hauptperson nicht. Laufen kann sie weiter.

## Menü

Am Anfang steht das Titelbild mit „Weiter“ (wenn es einen Stand gibt), „Neues Spiel“, „Zu zweit“, „Steuerung“,
„Einstellungen“ und „Beenden“. Esc öffnet im Spiel dasselbe Menü als Pause. Es geht mit Tastatur, Controller und Maus.
Vollbild und Lautstärke merkt sich das Spiel in `user://einstellungen.cfg`. Die Steuerung steht nur hier, im Spiel
selbst erklärt kein Text etwas.

**Das Buch oben rechts** heißt „Woher das kommt“. Es ist eine Art Nachspann: 48 Stellen aus dem Spiel, in der Reihenfolge, in der man sie erlebt, jede mit einem
kleinen Bild und dem, was dort passiert. Rechts steht in einfachen Sätzen, was es soll, und darunter, wer sich das schon gedacht oder untersucht hat. Man
kommt mit der Maus hin, mit rechts oder nach der letzten Zeile, geblättert wird mit links und rechts. Die Texte stehen
in `daten/quellen.json`, die Bilder in `assets/grafik/quellen/` (136×64).
Unten links steht, wo im Spiel man gerade ist (`teil`).
Faden und Gott kommen darin nicht vor, die Prüfung `menuebuch` achtet darauf.

## Controller

`rust/src/spiel/eingabe.rs` (Autoload `Eingabe`) verteilt alle Geräte. Erkannt werden Pro Controller, ein
Joy-Con-Paar und einzelne Joy-Cons, die quer gehalten werden. Bei Nintendo sind A und B sowie X und Y vertauscht
aufgedruckt, darum gelten dort beide.

Fällt ein Controller aus, geht das Spiel in die Pause.

## Zu zweit

Im Menü „Zu zweit“ wählen, dann auf dem zweiten Gerät einen Knopf drücken. Bei einem Joy-Con-Paar geht auch
eine Hälfte, dort SL oder SR drücken. Ab da spielt die zweite Person die Katze (`Spielkatze`), mit einem Controller
oder den Pfeiltasten und Enter. Die Kamera folgt weiter der Hauptperson und rückt nur ein kleines Stück zur Katze.

- Die Katze läuft, springt, schleicht, maunzt und stupst Dinge an. Sie kann ihm auf die Schulter springen und kommt
  so auch Leitern hinauf.
- Bleibt sie zurück und ist nicht mehr im Bild, läuft sie ihm von selbst nach.
- Ist in dem Gebiet schon eine Katze unterwegs, übernimmt man genau die. Es gibt nie zwei.
- An der Klippe fällt nur er. Die Katze bleibt oben und ist später im Wald wieder da.
- Nötig ist sie nirgends. Alles geht auch allein, dann bleibt die Geschichte, wie sie ist.

## Bewegung

Die Zahlen stehen oben in `rust/src/figuren/hauptperson.rs`. An Höhe und Weite des Sprungs hängen alle Strecken,
deshalb prüft `--nur=gefuehl` sie mit.

- **Springen.** Am höchsten Punkt schwebt er einen Augenblick, danach fällt er schneller, als er gestiegen
  ist. Streift er mit dem Kopf nur knapp eine Ecke, rutscht er daran vorbei.
- **Landen und Bremsen.** Er federt in den Knien. Hört er aus dem Rennen auf, stemmt er sich dagegen. Beides
  wirbelt etwas Staub auf.
- **Schritte.** Jeder Ton kommt genau dann, wenn ein Fuß aufsetzt. Die Bilder dafür stehen als `schritte` in
  der JSON-Datei der Figur.
- **Stehen.** Steht er lange still, sieht er sich um oder richtet den Kragen. Nach oben schaut er dabei nie.

**Am Faden** geht er auch weiter, wenn viereinhalb Sekunden lang niemand etwas drückt (`geht_weiter` an der
Hauptperson, nur in `aufbruch` und `wald`). Er denkt sich dazu einen Grund aus. Zurück geht es etwas langsamer.

## Unterwegs

Alles läuft über E oder W, dieselbe Taste wie das Hochziehen. An jeder Stelle geht es um eine Sache, davor und
danach ist Ruhe. Nichts läuft davon, nichts verfolgt ihn über längere Strecken, und wer etwas falsch macht,
verliert höchstens ein paar Schritte. Sterben kann er nicht.

| Stelle | Was dort zu tun ist | Knotentyp |
|---|---|---|
| Schlucht im Wald | Der Stamm trägt, bis er drüben ist. Fällt er später hinein, kommt er auf beiden Seiten wieder hoch. | `Bruch` |
| Drei Stellen im Wald | Etwas hält ihn auf. Geht er weiter, gibt es nach einer guten Sekunde nach. | `Zerren` |
| Pilze, Kräuter, Beutel im Wald | E nimmt sie mit. Wer nichts sammelt, dem fehlt nichts. | `Sammelbar` |
| Kochstelle | E pustet in die Glut, setzt sich ans Feuer, rührt um und isst, wenn der Deckel klappert. Wärme und Essen helfen dem Bein. Loslaufen steht jederzeit wieder auf. | `Kochstelle` |
| Nacht am Lager | Am Feuer wird es dunkel, und am Rand des Lichts sitzt jemand. Holz liegt herum, E nimmt es und legt es nach. Ohne Feuer kommen sie her und tun nichts. Bleibt er sitzen, nickt er ein. Weitergehen darf er auch, hinten wird es von allein hell. | `Lagernacht`, `Kochstelle` |
| Spielkasten | Ein Automat mit Blechmann: springen, ducken, drei Runden. Der bei den Häusern lässt sich gewinnen, die am Anfang und in der Stadt spielen sich selbst. Links oder rechts halten geht weg. | `Kasten`, `Kastenspiel` |
| Leute in der Stadt | E nimmt ihnen aus der Hand, was sie tragen. Sie machen ohne weiter. | `Npc` |
| Leere Wohnung im Neubau | Neue Möbel stehen im Viertel herum. Er trägt sie hinter die gelbe Tür und stellt sie hin, wo er will. Lampe und Radio gehen dort an, auf den Stuhl setzt er sich mit der Taste nach unten. | `Moebel`, `Wohnung` |
| Stamm am Seil | Er schwingt über einem Schlammloch. Mitfahren geht, durch den Schlamm waten auch. | `Pendel` |
| Kabel im Verfallsviertel | Es schlägt alle paar Sekunden zu und kündigt sich an. Er wartet oder wirft eine Dose an den Sicherungskasten, dann ist es tot. | `Takt`, `Sicherung`, `Wurfding` |
| Hunderudel | Sie schlafen, streunen, fressen und streiten auch ohne ihn. Bemerkt ihn einer, schaut er erst, dann knurrt er, dann rennt er. Klettern können sie nicht. Steine erschrecken sie, Futter lenkt sie ab, Dosen locken sie weg. | `Rudel`, `Rudelhund`, `Versteck`, `Dach` |
| Der Abend | Weit weg schlägt einmal die Glocke, dann wird es dunkel. Nachts sehen die Hunde schlechter. | `Tageslauf` |
| Schlafplatz | E legt ihn hin, die Tür geht zu, und es ist der nächste Morgen. Dabei wird gespeichert, genau wie am Anfang jedes Gebiets. | `Schlafplatz`, `Spielstand` |
| Der Jäger | Er geht in den Häusern um und jagt nach Gehör. Schleichen hört er nicht, Rennen, Scherben und Dosen schon. Bevor er springt, klickt er und duckt sich. Hunde holt er sich auch. | `Jaeger`, `Tritt` |
| Stock und Fackel | E hebt ihn auf. Hält er ihn vor sich, bleiben Hunde auf Abstand, beim Schlag bricht er oft. An einem Feuer wird er zur Fackel, die brennt anderthalb Minuten, und kein Tier kommt heran. Regen löscht sie. | `Stock` |
| Bus | Er rollt los, sobald die Hauptperson weit genug vorn auf dem Dach steht. Steht sie davor, bleibt der Bus stehen. | `Rollt` |
| Der Verrückte bei den Häusern | Er sieht aufrecht Gehende von Weitem und Geduckte erst aus der Nähe. Bevor er losrennt, horcht er gut zwei Sekunden. Dunkle Türen und Wracks verstecken, eine Dose lockt ihn weg. Erwischt er die Hauptperson, stößt er ihn um und haut ab. | `Verrueckter`, `Versteck` |
| Keller | Unter dem Dampf kommt er geduckt immer durch. Die Kiste gehört unter die Leiter, weil unten Sprossen fehlen. | `Takt`, `Schiebbar`, `Leiter` |
| Steg | Bleibt er lange stehen, bricht das Brett. Unten steht eine Leiter. | `Bruch`, `Leiter` |
| Tür nach der dritten Straße | Sie geht zu ihm hin auf. Solange er drückt, drückt er sie zu. | `Tuer` |
| Kran im Neubau | Die Last schwingt langsam. Er steigt auf, wartet und steigt drüben ab. Fällt er, führt eine Leiter zurück. | `Pendel` |
| Bach im offenen Land | Trittsteine führen hinüber. Hindurchwaten geht auch, nur langsamer. | `Wasser` |
| Pferde | Zu tun gibt es nichts. Bleibt er stehen, kommt eins. Rennt er, rennen alle mit. | `Pferd` |
| Gewitter | Eine Böe sieht man zuerst im Gras, sie kommt immer von rechts. Aufrecht kommt er kaum gegen sie an, geduckt schon, und links von einem Felsen ist es still. | `Land` |
| Tiere wie Steine | Sie spüren Wellen. Rennen, Springen und ein Steinwurf machen viele, Schleichen fast keine. Wacht eins auf, hebt es erst den Kopf, dann kommt es, dann schnappt es. An Land geht es nicht. | `Brocken`, `Ente` |
| Schwimmen und Tauchen | Wo es tief ist, schwimmt er. Nach unten taucht er, und wenn die Luft knapp wird, kommt er von selbst wieder hoch. | `Wasser` |
| Rohre an der Hütte | E klopft an eins. Die Frösche rufen etwas vor, und wer es nachmacht, bekommt mehr davon. | `Rohrspiel` |
| Floß | E stößt es mit der Stange an, das macht Wellen. Geduckt paddelt er mit der Hand, das ist langsam und leise. Unter tiefen Ästen muss er sich ducken. | `Floss` |
| Glühwürmchen | Unter den Bäumen sieht er fast nichts. Bleibt er stehen, kommen sie, und bald blinken sie zusammen und zeigen den Weg. | `Gluehwuermchen` |
| Planke | Drei Lücken, eine Planke. Er legt sie hin, geht hinüber und nimmt sie wieder mit. Fällt sie ins Wasser, liegt sie wieder da, wo sie zuletzt lag. | `Planke`, `Luecke` |
| Der tiefe See | Er steigt auf den größten Stein und wartet. Unterwegs schwankt er mit, setzt sich hin und schaut hoch, wenn der Riese über ihm ist. Jede Taste geht vor. | `AufDemSee`, `Mitfahrt` |

Ist etwas nah, wird der Bildrand dunkler, und ein tiefer Ton kommt dazu (`spannung` am Gebiet).

## Klang und Musik

- **Jedes Gebiet hat ein eigenes Stück** (`musik` am Gebiet). Es fängt erst nach einer Weile an, läuft einmal durch,
  dann ist es bis zu anderthalb Minuten still. Ist etwas nah, wird sie ausgeblendet und kommt danach wieder. Kurz nach der
  Glocke, auf der Klippe, beim Jäger und beim ersten Sonnenaufgang im Neubau spielt nichts.
- **Räume klingen verschieden.** Straße, Wald, Haus, Keller, die Leere und der Rohbau haben eigenen Hall. Im Haus hört
  man von draußen nur noch das Dumpfe. Einzelne Stellen legst du mit einem `Klangraum` fest.
- **Schritte, Stimmen, Hunde und Türen gibt es in mehreren Fassungen**, nie zweimal hintereinander dieselbe. Eine
  weitere Fassung heißt wie die erste mit Zahl dahinter: `stein.wav`, `stein_2.wav`, `stein_3.wav`.
- **Was links passiert, kommt von links.**
- **Die kurzen Klänge rechnet `werkzeuge/` aus.** Tiere haben einen Kehlkopf und einen Rachen (`klang_tiere.py`,
  `klang_kehle.py`), Glocken und Metall viele Teiltöne, die verschieden schnell verklingen (`klaenge.py`). Neu machen:
  `python3 werkzeuge/klaenge.py --neu ente`.
- **Anspannung hat zwei Lagen**, erst ein tiefer Puls, dann dünne Saiten. Alles andere wird dabei leiser.

Lautstärken stellst du in `default_bus_layout.tres` ein: Effekte, Umgebung, Musik und Bauch (die Anspannung).

## Immer dieselbe Straße

Hinter dem Steg liegt ein Stück Straße, das dreimal hintereinander kommt, jedes Mal hinter einem Torhaus.
Die drei Stücke stehen wirklich nebeneinander und sind 560 Pixel lang, also immer länger, als das Bild breit
ist. Dichter Nebel verdeckt den Hintergrund, der sonst verraten würde, dass er weitergeht.

- **Was er tut, bleibt.** Wirft er die Dose, liegt sie in der nächsten Straße schon dort. Macht er den Käfig
  auf, ist er in der nächsten auch offen (Knoten `Schleife`).
- **Der Vogel.** Er hüpft an die offene Tür, schaut hinaus und setzt sich wieder in den Käfig. Erst in der
  übernächsten Straße ist er weg. Dann sitzt er später am Brunnen im Neubauviertel.
- **Der Spiegel.** Sein Bild trägt einen Faden, so dünn wie bei allen anderen. Beim zweiten Mal hängt es eine
  halbe Sekunde hinterher. Beim dritten Mal bleibt es stehen, wenn er weitergeht. Den Kopf dreht es dabei nie
  (Knoten `Spiegel`).
- **Der Rest.** Die Laterne flackert und ist dann aus, und es wird stiller.

## Die Straße

Die Straße läuft vom Kanal links bis unter die Terrasse rechts, die Hauptperson fängt in der Mitte an. Nichts
schickt ihn in eine Richtung: Die Kamera schaut nicht voraus, die Laternen sind gleich hell und stehen
gleich weit auseinander, niemand geht vor oder wartet auf ihn, und kein Satz nennt einen Ort. Bunter wird
es mit jedem Stück, das er gesehen hat, egal in welche Richtung.

Dafür liegt überall etwas Kleines. Manches passiert im Vorbeigehen (Laub, eine Pfütze, klingende
Gehwegplatten), manches nur, wenn er stehen bleibt (ein Fisch, ein Papierboot, eine Spielzeugbahn), und
manches will angefasst werden (eine Klingel, ein Schachbrett, ein Kaugummiautomat). Keine dieser Sachen
hat eine Folge, und das Spiel zählt sie nicht.

Jede ist ein Knoten vom Typ `Kleinigkeit` unter `Welt/Entdeckungen` in `gebiete/stadt.tscn`. Bild, Anlass,
Reichweite, Tempo und Ton stellst du dort im Inspektor ein. Die Bilder liegen in
`assets/grafik/stadt/klein/`.

**Mehrere Abende.** Er kann so oft wiederkommen, wie er will, es ist immer derselbe Abend. Die Leute sagen dasselbe, aber er
weiß mehr und hat andere Antworten. Was in der Stadt passiert, passiert jedes Mal wieder.

| Stelle | Was dort zu tun ist | Knotentyp |
|---|---|---|
| Sein Zimmer | Licht an und aus, ins Heft schauen, schlafen. Danach ist wieder derselbe Abend. | `Daheim`, `Buch` |
| Zwei Kinder mit Ball | Sie werfen ihm den Ball genau zweimal zu, dann nie wieder. | `Zuwerfen` |
| Der Hund | Bringt den Stock zurück, so oft man will. | `Stadthund` |
| Der Blumentopf | Fällt jeden Abend an derselben Stelle. Wer darunter steht, fängt ihn. | `Blumentopf` |
| Der Ball vom Ballkind | Fängt er ihn vor der Grenze ab, bekommt das Kind ihn zurück. | `Ball` |
| Kaugummiautomat | Gibt alle 14 Sekunden etwas her. Ein Mann klopft, dreht sich, stampft auf und glaubt daran. Hauen darf man auch. | `Automat` |
| Vor dem Amt | Einer nach dem anderen rüttelt an der Tür und stellt sich wieder an. Wer sich dazustellt, kommt nicht dran. | `Schlange` |
| Mülleimer | Er qualmt, und keiner schaut hin. Neben dem Brunnen steht ein Eimer. | `Rauch`, `Eimer` |
| Möbel und Kleinkram | Was er trägt, kommt mit über die Terrasse und bleibt drüben. In der Stadt steht es am nächsten Abend wieder da. | `Moebel` |

Im Verfallsviertel steht dazu in einer offenen Bude der **Ratekasten** (`Ratekasten`, `Ratespiel`): links oder rechts, und er
hat schon geraten. Er lernt nur aus dem, was man gedrückt hat, und schummelt nicht. Nach zwei Runden klemmt die Klappe,
und man sieht es vorher. Wer dann immer das andere drückt, gewinnt, und danach kommt ein Zettel heraus, der schon die ganze
Runde ein Stück herausschaute: Darauf steht genau, was man gedrückt hat. Wer einmal nicht das andere nimmt, verliert
eine Lampe, und an der Stelle stimmt der Zettel nicht.

**Die Nachbarin.** Erzählt die Hauptperson vom Sturz, sagt sie: „Gestürzt? Du stehst doch.“ Danach geht es um
Kartoffeln. Dass er anders ist als vorher, spricht sie nicht an.

**Die Katze.** Kurz nach diesem Gespräch kommt sie von hinten die Straße entlang, streicht ihm um die Beine, setzt
sich, blinzelt und putzt sich. Geht er weiter, läuft sie ein paar Schritte mit und bleibt dann sitzen. Duckt er sich
neben ihr, kommt sie noch einmal. Niemand sagt etwas dazu, sie führt nirgendwohin, und sie kommt nur dieses eine Mal
(Knoten `Katzenbesuch`).

## Das Ende der Straße

**Der Ball.** Geht die Hauptperson nach dem letzten Haus weiter, fliegt dem Kind der Ball daneben. Es rennt
hinterher, der Faden wird straff, es bleibt mit ausgestrecktem Arm stehen und spielt danach ohne Ball
weiter. Der Ball rollt an der Treppe vorbei unter die Terrasse. Dort liegt alles, was je so weit gerollt
oder geweht ist, auch ein Schaukelpferd wie das im Verfallsviertel, nur heil. Die Hauptperson kann den Ball
aufheben und wieder ablegen. Liegt er neben dem Kind, schaut es ihn kurz an und spielt ohne ihn weiter.
Darauf weist im Spiel nichts hin.

**Die Treppe.** Nach dem Gespräch mit der Nachbarin geht der alte Mann vom Brunnen zur Treppe und öffnet
das Törchen, vorher ist es zu, und die Hauptperson rüttelt nur daran. Ab dem zweiten Abend steht es von Anfang an offen. Er steigt bis zur 17. Stufe, dort wird sein Faden straff, und er dreht um.
Das wiederholt er für immer. Bis zu dieser Stufe ist die Treppe ausgetreten, darüber ist sie wie neu.
Auf die Hauptperson wartet er nicht. Oben setzt sich die Hauptperson mit derselben Taste auf die Bank, aber nur, wenn
man es will.

**Die Totale.** Die Stadt ist ein gemaltes Bild (`assets/grafik/stadt/panorama.png`), davor steht die
echte Straße. Die 536 Fäden darin sind einfache Linien ohne Physik, sie werden einmal gebaut und danach
nur noch gezeichnet. Wo sie anfangen, steht in `panorama.json`. Bildmitte, Zoom, Dauer und Stille stellst
du in `gebiete/stadt.tscn` am Knoten `Ablauf` ein.

## Hinter der Terrasse

**Wieder derselbe Abend.** Fängt der Abend von vorn an, schlägt einmal die Glocke, und ein kurzer Zug geht durch
alle Fäden, auch durch die in der Totalen. Sonst schlägt sie nie. Der Zeitraffer läuft auf der Totalen, `gebiete/tageszeit.rs` kennt Himmel und
Licht zu jeder Tageszeit. Danach darf die Hauptperson die ganze Straße noch einmal ablaufen. Setzt sie sich wieder
auf die Bank, läuft der Tag noch einmal durch. Der Titel kommt nur beim ersten Mal.

**Die Störungen noch einmal.** Auch am nächsten Abend gehen die Fenster an, alle halten inne, und alle gehen im
selben Schritt. Der Spielstand merkt sich vom ersten Abend, wo die Hauptperson dabei war. Kommt sie dort wieder
vorbei, egal von welcher Seite, passiert es genauso noch einmal (Knoten `Stoerungen`).

**Der Staub.** Wo die Hauptperson geht, bleiben ihre Abdrücke, solange sie im Viertel ist (Knoten `Spuren`).
Eine alte Spur liegt schon da. Sie kommt vom Rand des Viertels und hört mitten auf der Straße auf, die letzten
neun Abdrücke sind verwischt. Der Verrückte hat dieselben Sohlen und denselben Schritt, auch von ihm bleiben
Abdrücke zurück.

**Die Laternen.** Sie brennen erst, wenn er den Schaltkasten bedient. Das Licht läuft dann von Laterne zu
Laterne. Er muss es nicht tun. Der Verrückte schlägt nach ihnen, eine geht dabei meistens kaputt.

**Der Aufzug.** Im Korb des Gegengewichts liegt ein Stein, für einen Menschen braucht es drei. Links davon
liegen noch drei weitere. Er trägt immer nur einen, auch beim Klettern. Löst er auf der Bühne den Haken und
der Korb ist zu leicht, ruckt sie nur kurz. Festsetzen kann er sich nicht: Aus dem Schacht kommt er mit
einem Sprung an die Kante, und eine leere Bühne holt er von unten zurück.

**Der Morgen.** Die Zeit hängt am Weg, stehen bleiben hält sie an, umkehren dreht sie nicht zurück. Die
Werte stehen in `gebiete/neubau.tscn` am Knoten `Ablauf`. Ist die Sonne da, geht es nach rechts weiter.

**Die Wohnung.** Sechs Möbel stehen zwischen den Häusern, die Wohnung liegt im lila Haus hinter der gelben Tür. Wo er
etwas hinstellt, merkt sich der Spielstand. Radio und Pflanze passen auf den Tisch, das Bild hängt sich an die Wand.
Steht die Lampe drin, sieht man von draußen zwei helle Fenster.

## Das offene Land

Kein Mensch, kein Haus, kein Faden, und nichts, das ihm folgt. Der Tag hängt wieder am Weg (`zeiten` am Knoten
`Ablauf`, Typ `Land`). Kehrt er um, kann er bis ins Neubauviertel zurück, dort ist es dann genauso spät.

**Das Gras.** Es ist ein Bildstreifen, der dem Boden folgt (Knoten `Gras`). Der Shader `halm.gdshader` biegt die
Halme im Pixelraster: im Wind, in der Böe und dort, wo er geht. Lerchen fliegen daraus auf, Hasen laufen weg.

**Die Pferde.** Drei wilde Pferde grasen auf der Wiese. Steht er gut zwei Sekunden still, kommt das nächste zu ihm
und senkt den Kopf. Geht er danach weiter, läuft es bis zum Ende der Wiese hinter ihm her und schaut ihm nach. Hat
eins den Kopf gesenkt, ist es am nächsten Morgen am See. Das steht nirgends, und nötig ist es auch nicht.

**Das Gewitter.** Alle paar Sekunden kommt eine Böe, ab und zu ein Blitz und danach der Donner. Ein Blitz ist ein
einzelnes, weiches Aufhellen, nichts flackert. Wartet er hinter einem Felsen, ist es nach 80 Sekunden auch vorbei.

**Der See.** Er spiegelt, was im Bild darüber ist (Knoten `Wasser`). Auf den flachen Stein setzt er sich mit derselben
Taste wie auf die Bank, oder von selbst, wenn er lange daneben steht. Erst dann wird es Nacht. Aufstehen kann er
jederzeit, die Nacht geht trotzdem weiter. Am Morgen hört der Abschnitt auf.

## Der Sumpf

Kein Mensch und kein Faden. Alles hier hängt an einer Sache: Das Wasser merkt sich, was sich bewegt. Jeder
Schritt, jeder Wurf und jede Ente schickt einen Ring los, und den sieht man auch. Die großen Tiere (`Brocken`) haben wie
alle anderen Hunger, Angst und ein Revier. Haben sie gefressen, lassen sie ihn in Ruhe. Kommt das alte Tier mit ihm auf
dem Rücken, tauchen die anderen kurz ab und ziehen davor oder dahinter vorbei (`spur` am `Brocken`).

**Allein und zu zweit.** Wo das Wasser tief ist, springt ihm die Katze auf die Schulter.

**Der Moment auf dem See** (`AufDemSee`) kommt nur einmal. Erst verschwindet alles im Nebel, dann reißt er auf, und man
sieht, wie groß die Tiere werden. Die Musik dazu heißt „Frisson“ und ist von der Person, die sich das Spiel ausgedacht hat.
Sie liegt unbearbeitet in `assets/sounds/frisson.mp3` und läuft ab Sekunde 24, davor ist sie fast stumm. Der leise Aufbau, die
Stille und der laute Akkord gehören so zusammen, deshalb wird nichts daran angeglichen. Stattdessen schweigt der Sumpf, solange
sie läuft, und die Schritte der Riesen hört man erst, wenn der Akkord verklingt.

Gebaut wird die Szene von `werkzeuge/szenen/sumpf.py`. Wer etwas verschiebt, tut das am besten dort und lässt das Skript
noch einmal laufen, denn `gebiete/sumpf.tscn` wird dabei überschrieben.

## Die versunkene Stadt

**Schwimmen** (`rust/src/figuren/schwimmen.rs`). Die Luft reicht für 30 Sekunden, danach bleiben noch sechs, in denen er von
selbst nach oben will, bis er am letzten Schlafplatz aufwacht. Eine Anzeige gibt es nicht. Ab der Hälfte hört man sein Herz, das immer
schneller schlägt, vom Rand her wird es dunkel, und zweimal denkt er selbst daran. Unter einer Decke mit
`Luftblase` holt er Atem.

**Der lange Fisch** (`LangerFisch`) zählt, was wie lange im Wasser ist, und holt sich das Älteste. Ein schwimmendes Ding
(`Wurfding`) ist ihm so recht wie ein Mensch. In `schutz` kommt er nicht hinein, also unter Marktstände und zwischen Rohre.

**Der Schwarm** (`Schwarm`) wird nirgends gesteuert. Jeder Fisch achtet nur auf seine sieben nächsten Nachbarn. Mit `zieht`
wandert er hin und her, und wer genug von ihnen um sich hat, den sieht der lange Fisch nicht.

**Meeresleuchten** (`Meeresleuchten`). Nachts glimmt das Wasser um alles, was sich bewegt, auch um den Fisch. Man sieht ihn also kommen.

Gebaut wird die Szene von `werkzeuge/szenen/versunken.py`, die Häuser und ihre Maße stehen in `PLAN` in `werkzeuge/versunken.py`.

## Dialoge

- Sprechblasen, während man läuft
- Mehrere Antworten oder Schweigen; Schweigen ist ein eigener Eintrag, den man auswählt
- Kein Zeitlimit. Läuft man weg, pausiert das Gespräch und geht beim Zurückkommen weiter.
- NPCs zögern und variieren ihre Sätze, ihre Haltung bleibt gleich.
- Texte liegen als JSON in `daten/dialoge/` (Ausschnitt):

```json
{
  "person": "nachbarin",
  "haltung": "Es soll alles bleiben, wie es ist.",
  "start": "gruss",
  "knoten": {
    "gruss": {
      "saetze": ["Da bist du ja.", "Ach. Du."],
      "zoegern": 0.8,
      "antworten": [{ "text": "Ich war im Wald.", "weiter": "wald" }],
      "schweigen": { "weiter": "still" }
    }
  }
}
```

Eine Antwort mit `kennt` gibt es erst, wenn er diesen Knoten an einem früheren Abend schon gehört hat. Mit `statt` steht sie
dann an der Stelle einer anderen.

Alle Felder erklärt der Kopf von `rust/src/spiel/dialog.rs`. Mit `straff` zieht sich beim Zögern der
Faden der Figur straff, danach kehrt sie zu ihrer Haltung zurück.

Ein Prüfskript kontrolliert: Alle Sprünge existieren, jede Frage bietet Schweigen an, und
Wörter wie „Faden“ oder „Gott“ kommen nicht vor.

## Das Gebirge

**Kälte** (`Kaelte`). Sie steigt im Wind und fällt im Windschatten, in Höhlen und am Feuer. Man sieht es am Atem, am Gang und am
weißen Rand im Bild. Wird es zu viel, setzt er sich kurz hin, mehr passiert nicht.

**Feuer** (`Feuerplatz`). Holz liegt unter dem Schnee. Er trägt es zum Steinring, legt es hin und schlägt Funken.

**Der Sturm** (`Gebirge`). Wer weiterläuft, kommt nach einer Weile wieder an derselben Stelle an und sieht dort die eigenen Tritte.
Bleibt er stehen, reißt es kurz auf, und er sieht, wo es weitergeht. Die Schritte neben ihm gehören niemandem.

**Ziegen und Vogel** (`Ziege`, `GrosserVogel`). Die Ziege geht nur dort, wo der Schnee hält. Der Vogel kündigt sich mit Schatten
und Schrei an, und unter einem Fels findet er nichts. Die Murmeltiere (`Murmeltiere`) pfeifen noch etwas früher.

Gebaut wird die Szene von `werkzeuge/szenen/gebirge.py`, die Eishalle darin von `werkzeuge/szenen/eishalle.py`.

## Das grüne Tal

**Obst** (`Obstbaum`). Beim ersten Bissen werden die Farben kräftiger. Vom selben Baum noch einmal hilft es weniger, und am nächsten
Tag ist es nie ganz wie beim ersten Mal.

**Das Zicklein** (`Kitz`) läuft ihm nach, auch auf den Baum und durch den See. Auf der Wiese dahinter versteckt es sich und wartet,
bis er es findet. Den Berg hinauf geht es nicht mit.

**Klangsteine** (`Klangsteine`). Acht Steine, acht Töne. Hört er auf zu spielen, kommt es als Echo zurück.

**Bleiben** (`Tal`). Gezählt werden die Nächte hintereinander. Wer über den Wolken schläft, fängt unten wieder bei null an. Nach der
dritten setzt er sich an den Baum, die Tage laufen vorbei, und es kommt ein eigenes Ende (`bleiben` in `haupt.rs`).

Gebaut wird die Szene von `werkzeuge/szenen/tal.py`.

## Gedanken

Manchmal geht ihm etwas durch den Kopf (`rust/src/ui/gedanken.rs`, Texte in `daten/gedanken.json`). Es steht klein
neben ihm, kommt stockend, bricht ab, und nach ein paar Sekunden fallen die Buchstaben weg. Bis zum Riss denkt er in
kurzen ganzen Sätzen, danach nur noch in Bruchstücken, und einzelne Buchstaben sind kaum zu lesen.

- Jede Stelle hat eins davon: `x` (dort geht er vorbei), `bei` (jemand aus dieser Gruppe ist in der Nähe) oder `folgt`
  (kommt gleich nach dem vorigen).
- Dazu kommen Gedanken, wenn er lange dasteht oder umgeworfen wurde.
- Beim ersten Menschen in der Stadt stutzt er: „ich hatte doch … auch“. Vor dem Spiegel auch.
- Mit `ab` und `bis` gilt ein Gedanke erst ab diesem oder nur bis zu diesem Abend (der erste ist 0).
- Mitten im Gespräch und wenn es gefährlich ist, denkt er nichts. Es gelten dieselben verbotenen Wörter wie in den
  Dialogen.

## Träume

Legt er sich schlafen, träumt er (`rust/src/traeume.rs`). Jeder Traum ist ein kleines Spiel mit Dingen aus seinem
Alltag. Verlieren kann man in keinem, und jeder hört auch von selbst auf. Beim Aufwachen bleibt ihm ein halber Satz.

| Traum | Was man tut |
|---|---|
| Die letzte Bahn | Auf der Bank näher rutschen, aber nicht zu schnell. Sonst rückt sie weg. |
| Die Schirme | Von oben herausfinden, welcher Schirm der eigene ist, und ihn ins Licht bringen. In der dritten Runde geht er um ein Viertel gedreht. |
| Das Band | Aus drei Teilen ein Haus bauen. Hinten wird es wieder zerlegt, außer man stellt es ans Fenster. |
| Die Nummer | Auf die 48 warten. Oder klopfen, eine neue ziehen, die Tür aufmachen. |
| Sein Zimmer | Jedes Mal, wenn das Licht angeht, ist etwas verrückt. Zurechtrücken, sechsmal. |
| Die Rolltreppe | Gegen die Treppe nach oben laufen, die nach unten fährt. Was oben leuchtet, wird grau, sobald er es hat. Er kann auch umdrehen und hinausgehen. |
| Der Koffer | Dinge aus dem Regal einpacken. Mit mehr als dreien geht er nicht zu, also muss etwas wieder hinaus. |

Welcher kommt, hängt davon ab, wo er schläft, und davon, was er abends in seinem **Heft** aufgeschlagen hat
(`daten/buch.json`). Im selben Bett kommt derselbe Traum wieder, in einem neuen Bett einer, den er noch nicht hatte. Kennt er
dort alle, kommt der, den er am längsten nicht hatte. Mit dem Heft sucht man sich einen anderen aus (die Zeichnungen heißen `assets/grafik/traum/seite_*.png`). Die Hintergründe stehen in
[LESESTOFF.md](LESESTOFF.md). Rot ist in den Träumen nichts, und niemand hängt an etwas.

## Technik

- Godot 4.7.2, Standard-Version (ohne .NET)
- Der Spielcode ist Rust und läuft als GDExtension ([godot-rust](https://godot-rust.github.io)).
  GDScript gibt es nur noch in den Prüfungen (`tests/`) und in `werkzeuge/pruefe_farben.gd`.
- Spielraster 480×270, Nearest-Neighbour, ganzzahlige Skalierung, Fenster startet in 3×
- Bewegt wird feiner als im Spielraster: `rust/src/spiel/bild.rs` zeichnet das Bild bis zu sechsmal so fein, die
  Physik-Interpolation gleitet zwischen zwei Rechenschritten. So laufen Kamera, Ebenen und Figuren zusammen weich.
  Deshalb bleibt `snap_2d_transforms_to_pixel` aus, und was sich bewegt, tut das im Physiktakt.
- Unter Linux läuft das Spiel direkt über Wayland, sonst über X11. Über XWayland würde das Bild auf einem skalierten
  Bildschirm noch einmal vergrößert und dabei unscharf.
- Die Schritte sind so gezeichnet, dass der Fuß am Boden stehen bleibt (`gang` in `werkzeuge/figuren.py`). Das Tempo
  dort und in `figuren/hauptperson.rs` muss zusammenpassen.
- Compatibility-Renderer, Ziel: 60 Bilder pro Sekunde
- Testgerät: Laptop mit Intel Core Ultra 7 (Lunar Lake) und NixOS
- Fäden außerhalb des Bildes werden nicht berechnet.
- Export-Presets für Linux und Windows
- Keine Netzwerkzugriffe, keine externen Dienste
- Platzhalter-Grafik (PNG), Töne (WAV), Umgebungen und Musik (OGG) liegen fertig im Repo. Entstanden sind sie mit den
  Python-Skripten in `werkzeuge/`, die du zum Spielen und Bauen nicht brauchst. Zum Ersetzen
  legst du eine Datei mit gleichem Namen hin, vorhandene Dateien überschreiben die Skripte nicht.

## Szenenstruktur

```
rust/src/    der ganze Spielcode, geordnet wie die Ordner hier
bin/         der gebaute Code für Linux (.so) und Windows (.dll)
spiel/       haupt.tscn (Einstieg, Gebietswechsel), Autoloads Bild, Eingabe, Spielstand, Klang, Dialog
faden/       faden.tscn, der wiederverwendbare Faden
figuren/     hauptperson, katze, spielkatze (zu zweit), vogel, hund, rudelhund, hase, pferd, npc, verrueckter
kamera/      kamera.tscn
gebiete/     gebiet.tscn (Grundlage), aufbruch, wald, klippe, leere (mit Aufprall), forst, verfall, haeuser, stadt, neubau, land, sumpf,
             versunken, gebirge, tal
cutscenes/   cutscene.tscn (Grundlage), sturz.tscn
ui/          menue (Start und Pause), titelbild, ende, thema.tres
daten/       gedanken.json, buch.json (sein Heft), quellen.json (das Buch im Menü), dialoge/*.json, farben/*.tres
logo/        der Schriftzug als SVG
assets/      grafik/, cutscenes/sturz/, sounds/, schrift/
werkzeuge/   bauen.sh, Farbprüfung, Skripte für Platzhalter-Grafik und -Sounds
tests/       automatische Durchläufe und Prüfungen, controller/ ahmt Switch-Controller nach
```

Jede Rust-Klasse ist in Godot ein eigener Knotentyp. Ein Boden ist also ein Knoten vom Typ
`Boden`, ein Skript hängt nicht mehr daran. Seine Werte stellst du wie gewohnt im Inspektor ein.

Aufbau eines Gebiets:

```
Gebiet
├─ Hintergrund   Himmel und Silhouetten als Parallax2D-Ebenen
├─ Nebel
├─ Welt          Boden, Hindernisse, Kollision
├─ Figuren       Hauptperson, Katze, NPCs
├─ Vordergrund   Parallax2D
├─ Kamera
├─ Nachbearbeitung   Farbkraft und Vignette; nimmt allem die Farbe, nur dem Rot des Fadens nicht
└─ Ablauf        was nur in diesem Gebiet passiert (Typ Aufbruch, Wald, Leere, Forst, Verfall, Haeuser, Stadt, Neubau, Land, Sumpf, Versunken, Gebirge oder Tal)
```

Lichter (`gebiete/licht.tscn`) sind addierte Lichtscheine statt echter 2D-Lichter, das kostet
weniger Zeichenzeit. Den Übergang ins nächste Gebiet löst das Gebiet selbst aus.

Die Klippe steckt als Unterszene im Wald, damit dazwischen nicht geladen wird.

**Cutscenes** spielen eine Liste von Einstellungen ab: Bild, Dauer, Kamerafahrt, Ton. Die
Platzhalterbilder ersetzt du später durch gezeichnete. Der Faden liegt als eigene Ebene
darüber und lässt sich abschalten, falls er in den Zeichnungen schon enthalten ist.

## Der Faden

`faden/faden.tscn` ist eine Verlet-Kette, die vom Kopf nach oben aus dem Bild führt und dort
verblasst.

| Parameter | Wirkung |
|---|---|
| `laenge` | Länge in Pixeln |
| `spannung` | 0 hängt locker, 1 ist straff |
| `sichtbarkeit` | 0 unsichtbar, 1 voll sichtbar |
| `riss` | Stelle, an der er reißt (0 bis 1) |
| `dicke` | Breite in Spielpixeln |
| `hauchduenn` | noch schmaler, für alle außer der Hauptperson |
| `mitgehen` | 0 schleppt beim Gehen nach, 1 bleibt senkrecht |

Den eigenen Faden sieht man vom ersten Bild an. Im Wald bestimmt seine Spannung, wie zäh sich die Hauptperson bewegt. Dreht er um, wird der
Faden locker, und er geht leichter. Solange er am Faden hängt, folgt der Körper den Tasten 67 Millisekunden
später. Nach dem Riss ist diese Verzögerung weg.
Tiere haben keinen Faden. Der Faden der Hauptperson ist gut einen halben Spielpixel breit, die der anderen sind
noch schmaler (`hauchduenn`). Das geht, weil das Bild feiner gezeichnet wird als das Spielraster. Gerechnet wird die
Kette 60-mal in der Sekunde, gezeichnet in jedem Bild. Was nur der Kopf macht, das Wippen beim Gehen, kommt gedämpft in
der Kette an, und benachbarte Glieder gleichen sich an. So bleibt ein ruhiger Bogen.

Dieselbe Szene nutzen NPCs, die Cutscene und das abgerissene Stück in der Hand.

## Meilensteine

| # | Meilenstein | Inhalt | Du testest |
|---|---|---|---|
| 1 | Bewegung und Kamera | Projekt, Input Map, Export-Presets, Hauptperson (laufen, springen, ducken, hochziehen), Kamera mit Vorausblick, Testraum | Tastatur, Gamepad, Kameragefühl, Vollbild |
| 2 | Faden | Faden-Szene mit allen Parametern, Testraum mit Tasten dafür | wie er schwingt und reißt |
| 3 | Wald und Klippe | Katze, Steuerung ohne Text, zähe Bewegung, Nebel, Abrutschen, Hängen, Ast | ob alles ohne Erklärung verständlich ist |
| 4 | Cutscene | Sturz als Bilderfolge, Aufprall, Aufwachen, Fadenstück | Timing und Wirkung der Stille |
| 5 | Heimweg | Humpeln und Heilung, Leere, Verfallsviertel, verlassene Häuser, Farbverlauf | Streckenlängen und Stimmung |
| 6 | Dialogsystem | Sprechblasen, Antworten, Schweigen, JSON, Prüfskript, eigene Pixelschrift mit Umlauten | Lesbarkeit, Wählen beim Laufen |
| 7 | Stadt | NPCs mit Fäden, Grüße, erstes längeres Gespräch, Ende | ob die Stadt fremd wirkt, wie die Sätze klingen |
| 8 | Verrückter | kurzer Auftritt im verlassenen Gebiet, Durchlauf am Stück | den ganzen Abschnitt |

**Fertig** ist ein Meilenstein, wenn Godot ohne Fehler und ohne Warnungen aus dem Projekt
importiert und startet, ein Skript den neuen Teil mit simulierten Eingaben durchspielt und die
Bildschirmfotos aus dem Compatibility-Renderer stimmen.

Meine Testumgebung hat keine Grafikkarte, keinen Ton und kein Gamepad. Spielgefühl, Klang,
Bildrate auf dem Testgerät, Windows und ein echtes Gamepad kannst nur du prüfen.

## Vorschläge von mir (gelten mit deinem Okay)

- Im Wald sinkt das Tempo bis auf etwa 60 %.
- Das Humpeln heilt in etwa 3 Minuten Spielzeit. Jedes Mal, wenn er etwas aus eigener Kraft hinbekommt, wird es
  gleich etwas besser. Ganz gut wird es erst, wenn er einmal an einem Schlafplatz geschlafen hat.
- Kein Tod und keine Lebensanzeige. Gespeichert wird von selbst, am Anfang jedes Gebiets (erst ab dem Wald) und an Schlafplätzen. Es gibt vier Spielstände,
  `Spielstand.stand` sagt, welcher läuft. „Hier speichern“ in der Pause legt den letzten Punkt auf einen anderen Platz, nicht die genaue Stelle.
  Schlafplätze gibt es im Verfallsviertel, in den Häusern, in seinem Zimmer, im Sumpf und in der versunkenen Stadt.
  Startmenü und Pause mit „Spielstände“, „Zu zweit“, „Steuerung“ und „Einstellungen“.
- Der Verrückte stößt die Hauptperson nur um.
- Das erste längere Gespräch führt die Hauptperson mit einer älteren Nachbarin vor dem eigenen Haus.
- In Testversionen springen die Zifferntasten direkt zu den Gebieten.

Was noch zu entscheiden ist, kommt nach [OFFEN.md](OFFEN.md). Was als Nächstes gebaut wird, steht in [AUSBAU.md](AUSBAU.md).

## So testest du

Godot 4.7 (Standard) von godotengine.org laden. Projekt einmal holen:

```bash
git clone -b claude/exciting-goldberg-hatkxs https://github.com/Dev-Joel-S/tethered.git
```

Später reicht `git pull`. Dann `project.godot` in Godot öffnen und F5 drücken.

Beim Start aus Godot springen die Zifferntasten direkt zu einer Stelle:

| Taste | Stelle | Taste | Stelle |
|---|---|---|---|
| 1 | Hinter dem Haus | 7 | Wald im Regen |
| 2 | Wald | 8 | Verfallsviertel |
| 3 | Klippe | 9 | Verlassene Häuser |
| 4 | Sturz | 0 | Stadt |
| 5 | Aufprall | ß | Treppe, das Gespräch ist schon vorbei |
| 6 | Leere | ´ | der erste Titel |
| Rücktaste | Zeitraffer, wieder Abend | | |

Alles ab dem Neubauviertel startest du über den Durchlauf unten mit `--start=neubau`, `land`, `sumpf`, `versunken`, `gebirge`
oder `tal`.

Die Testräume in `tests/` startest du mit F6: `testraum_bewegung`, `testraum_faden`,
`testraum_dialog`.

**Automatische Prüfungen**

```bash
# Eingaben, Faden, Dialoge, Ball, Treppe, Aufzug, alle Strecken, Neustart
godot --headless --path . --fixed-fps 60 res://tests/pruefung.tscn
# Nur einzelne Teile davon
godot --headless --path . --fixed-fps 60 res://tests/pruefung.tscn -- --nur=dialoge,ohne_fuehrung
# Ein Bot spielt den ganzen Abschnitt durch und muss in der Stadt alles entdecken
# Dasselbe mit echten Tasten oder Knöpfen: wasd, pfeile, kreuz (Steuerkreuz) oder stick
godot --headless --path . --fixed-fps 60 res://tests/durchlauf.tscn -- --start=aufbruch --bis=ende --geraet=stick
# Das andere Ende: Der Bot schläft dreimal im grünen Tal
godot --headless --path . --fixed-fps 60 res://tests/durchlauf.tscn -- --start=tal --bis=bleiben --bleiben=ja
# Eine halbe Stunde planlos durch die Stadt bummeln
godot --headless --path . --fixed-fps 60 res://tests/durchlauf.tscn -- --start=stadt --bis=ende --bummeln=ja --max=1800
# Vier Minuten planlos durchs Neubauviertel, danach muss der Bot trotzdem ans Ende kommen
godot --headless --path . --fixed-fps 60 res://tests/durchlauf.tscn -- --start=neubau --bis=ende --bummelzeit=240
# Erst 40 Sekunden normal spielen, dann 70 planlos, danach muss der Bot trotzdem in der Stadt ankommen
godot --headless --path . --fixed-fps 60 res://tests/durchlauf.tscn -- --start=haeuser --bis=stadt --erst=40 --bummelzeit=70
# Einzelne Stellen eines Gebiets fotografieren, braucht einen Bildschirm
godot --path . --fixed-fps 60 res://tests/foto.tscn -- --szene=neubau "--bei=80,200;600,200" --bilder=/pfad
godot --headless --path . --fixed-fps 60 res://tests/durchlauf.tscn -- --start=aufbruch --bis=ende
# Dasselbe zu zweit, ein zweiter Bot spielt die Katze
godot --headless --path . --fixed-fps 60 res://tests/durchlauf.tscn -- --start=aufbruch --bis=ende --zuzweit=ja
# Switch-Controller, nur unter Linux: legt nachgemachte Geräte an und drückt jeden Knopf
sudo python3 tests/controller/pruefe.py
# Was ein Bild kostet, braucht einen Bildschirm. Mit --aus=Nebel bleibt ein Teil weg
godot --path . --fixed-fps 60 --audio-driver Dummy res://tests/messung.tscn -- --szene=stadt --bei=1400
# Nur der Faden ist rot
godot --headless --path . -s werkzeuge/pruefe_farben.gd
```

**Trailer**

```bash
# Dreht alle Stellen im echten Spiel und schneidet sie, braucht xvfb-run und ffmpeg
python3 werkzeuge/trailer.py drehen
python3 werkzeuge/trailer.py schneiden
```

Oben in `werkzeuge/trailer.py` steht der Schnitt, eine Zeile pro Einstellung, darunter die Musik. Mit `--klein` geht es
viel schneller, dann landet alles nur in `builds/`. Wo er steht und was er tut, steht in `tests/trailer.gd`. Der See
läuft genau auf die Musik, deshalb zählt die Zeit dort ab ihrem ersten Ton. Gedanken lässt der Trailer weg, die
Sprechblasen bleiben. Mit `--erzaehle` schreibt `tests/trailer.tscn` nur auf, wo gerade alle sind.

**Leistung**

`messung.tscn` lässt die Hauptperson laufen und schreibt auf, wie lange Rechnen und Zeichnen dauern. Zuletzt lagen
alle Gebiete bei höchstens 1,5 Millisekunden Rechenzeit und 40 Zeichenaufrufen pro Bild, für 60 Bilder pro
Sekunde sind 16,7 Millisekunden Zeit. Gemessen ist das ohne echte Grafikkarte, die Zeichenzeit auf dem
Testgerät sagt es also nicht. Wird ein Gebiet spürbar langsamer, zuerst hier messen und dann erst etwas ändern.

## So tauschst du etwas aus

| Was | Wo | Hinweis |
|---|---|---|
| Kleine Entdeckungen | `assets/grafik/stadt/klein/` | Alle Bilder einer Bewegung liegen nebeneinander, die Anzahl steht als `hframes` am Knoten. |
| Figuren | `assets/grafik/figuren/` | PNG ersetzen. Ändern sich Bildgröße oder Kopfhöhe, auch die JSON daneben. |
| Hintergründe, Häuser | `assets/grafik/<gebiet>/` | Bei Ebenen liegt der Boden auf Bildzeile 300. |
| Cutscene | `assets/cutscenes/sturz/` | Dauer, Fahrt und Faden stellst du in `cutscenes/sturz.tscn` ein. |
| Titel und Icon | `assets/grafik/titel.png`, `icon.png` | Gezeichnet in `werkzeuge/schriftzug.py`, Zeile für Zeile. Wo die Buchstaben stehen und wo der Faden ansetzt, steht in `titel.json`. |
| Schriftzug für außerhalb | `logo/` | SVG in Hell und Dunkel, bleibt in jeder Größe scharf. |
| Sounds und Musik | `assets/sounds/` | Gleicher Name, `.ogg`, `.wav` oder `.mp3`. `_schleife` läuft endlos, `musik_` ist das Stück eines Gebiets. |
| Texte | `daten/dialoge/`, `daten/buch.json`, `daten/quellen.json` | Danach die Prüfung laufen lassen. |
| Träume | `assets/grafik/traum/` | Gezeichnet in `werkzeuge/traeume.py`. |
| Farben | `daten/farben/` | Eine Palette pro Gebiet. |

## Code ändern und bauen

Zum Spielen und für alles in der Tabelle oben brauchst du das nicht. Für Änderungen am Code
installierst du einmal Rust und den Compiler für die Windows-Fassung, hier für Ubuntu und Debian:

```bash
sudo apt install build-essential gcc-mingw-w64-x86-64
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add x86_64-pc-windows-gnu
```

Danach baut ein Skript beide Fassungen nach `bin/`. Godot vorher schließen, es lädt den Code nur
beim Start.

```bash
werkzeuge/bauen.sh           # Linux und Windows, fertige Fassung
werkzeuge/bauen.sh schnell   # nur Linux, für zwischendurch
```

## Fertige Programme bauen

In Godot unter „Projekt > Exportieren“ sind Linux und Windows eingerichtet. Beim
ersten Mal bietet Godot dort die Exportvorlagen zum Herunterladen an. Die Programme landen in
`builds/`, das nicht ins Repo kommt. Neben dem Programm liegt jeweils die Bibliothek aus `bin/`,
die beiden gehören zusammen.

### Windows

`werkzeuge/windows.sh` packt `tethered.exe` und `tethered.dll` in `builds/Tethered-windows.zip`.

### AppImage

`werkzeuge/appimage.sh` packt das Spiel in eine einzige Datei, `builds/Tethered-x86_64.AppImage`. Das
Skript läuft auf Ubuntu oder Debian und braucht zusätzlich:

```bash
sudo apt install patchelf squashfs-tools libegl1
rustup target add x86_64-unknown-linux-musl
```

Vorn in der Datei steckt ein kleines statisches Programm (`werkzeuge/appimage/starter`), das kein FUSE
braucht. Es packt das Spiel beim ersten Start nach `~/.cache/tethered-appimage` aus und löscht dort die
vorige Fassung. `werkzeuge/appimage/AppRun` sucht danach den Lader des Systems und auf NixOS auch den
Grafiktreiber. Deshalb startet die Datei dort direkt, `appimage-run` geht aber genauso.
