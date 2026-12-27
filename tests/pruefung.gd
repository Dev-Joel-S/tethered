extends Node
## Automatische Prüfungen ohne Bild. Start:
## godot --headless --path . res://tests/pruefung.tscn

var _fehler := 0
var _anzahl := 0


func _ready() -> void:
	_eingaben()
	await _faden()
	_dialoge()
	await _gespraeche()
	await _stoerungen()
	await _viertel()
	await _ausweichen()
	await _neustart()
	print("%d Prüfungen, %d Fehler" % [_anzahl, _fehler])
	await Klang.still()
	get_tree().quit(1 if _fehler > 0 else 0)


func pruefe(bedingung: bool, was: String) -> void:
	_anzahl += 1
	if not bedingung:
		_fehler += 1
		printerr("FEHLER: " + was)


## Jede Aktion braucht Tastatur und Gamepad, und echte Ereignisse müssen sie auslösen.
func _eingaben() -> void:
	for aktion: String in ["links", "rechts", "springen", "ducken", "hochziehen", "auswahl_hoch", "auswahl_runter", "bestaetigen", "pause"]:
		var tasten := 0
		var pad := 0
		for e in InputMap.action_get_events(aktion):
			var probe: InputEvent = e.duplicate()
			probe.device = 0
			if probe is InputEventKey:
				tasten += 1
				(probe as InputEventKey).pressed = true
			elif probe is InputEventJoypadButton:
				pad += 1
				(probe as InputEventJoypadButton).pressed = true
			elif probe is InputEventJoypadMotion:
				pad += 1
			pruefe(probe.is_action_pressed(aktion), "%s reagiert nicht auf %s" % [aktion, probe.as_text()])
		pruefe(tasten > 0, aktion + " hat keine Taste")
		pruefe(pad > 0, aktion + " hat kein Gamepad")
	pruefe(InputMap.has_action("vollbild"), "vollbild fehlt")


## Alle Parameter des Fadens wirken, und er bleibt stabil.
func _faden() -> void:
	var f: Faden = (load("res://faden/faden.tscn") as PackedScene).instantiate()
	add_child(f)
	f.laenge = 200.0
	pruefe(is_equal_approx(f.anker.y, -200.0), "laenge versetzt den Anker nicht")
	f.spannung = 0.0
	await _bilder(90)
	var locker := _abweichung(f)
	f.spannung = 1.0
	await _bilder(120)
	pruefe(_abweichung(f) < locker, "spannung strafft den Faden nicht")
	pruefe(f.zugkraft() == Vector2.ZERO, "ungedehnter Faden zieht")
	f.verankern(Vector2(0, -300))
	pruefe(f.zugkraft().y < 0.0 and f.dehnung() > 0.4, "gedehnter Faden zieht nicht")
	var zaehler := [0]
	f.riss_passiert.connect(func(_p: Vector2) -> void: zaehler[0] += 1)
	f.gerissen = true
	f.reissen()
	pruefe(zaehler[0] == 1, "Riss wird nicht genau einmal gemeldet")
	pruefe(f.gerissen and f.zugkraft() == Vector2.ZERO, "gerissener Faden zieht noch")
	await _bilder(120)
	for p in f.punkte():
		pruefe(p.is_finite(), "Faden ist instabil")
	f.gerissen = false
	pruefe(not f.gerissen, "Faden lässt sich nicht zurücksetzen")
	f.queue_free()


func _abweichung(f: Faden) -> float:
	var groesste := 0.0
	for p in f.punkte():
		groesste = maxf(groesste, absf(p.x - f.global_position.x))
	return groesste


func _bilder(n: int) -> void:
	for i in n:
		await get_tree().physics_frame


## Diese Wörter würden erklären, was das Spiel nie erklärt.
const TABU: Array[String] = ["faden", "fäden", "gott", "götter", "marionette", "puppe", "schnur", "schnüre", "strippe", "strick", "gelenkt", "gesteuert", "seil", "—", "–", ";"]


## Jede Datei: Sprünge stimmen, Schweigen geht überall, jeder Weg endet, alle Zeichen sind in der Schrift.
func _dialoge() -> void:
	var schrift := ThemeDB.get_project_theme().default_font
	var dateien := DirAccess.get_files_at("res://daten/dialoge")
	pruefe(dateien.size() > 0, "keine Dialoge gefunden")
	for datei in dateien:
		var d := Dialog.lies(datei.get_basename())
		pruefe(not d.is_empty(), datei + " ist kein gültiges JSON")
		if d.is_empty():
			continue
		pruefe(not String(d.get("haltung", "")).is_empty(), datei + ": haltung fehlt")
		var knoten: Dictionary = d["knoten"]
		pruefe(knoten.has(d["start"]), datei + ": Startknoten fehlt")
		var texte: Array = (d.get("rueckkehr", []) as Array).duplicate()
		for k: String in knoten:
			var wo := "%s/%s" % [datei, k]
			var n: Dictionary = knoten[k]
			pruefe((n["saetze"] as Array).size() >= 2, wo + " hat keine zweite Fassung")
			texte.append_array(n["saetze"])
			if n.has("antworten"):
				var antworten: Array = n["antworten"]
				pruefe(antworten.size() >= 2 and antworten.size() <= 3, wo + ": zwei oder drei Antworten erwartet")
				pruefe(n.has("schweigen"), wo + " bietet kein Schweigen an")
				for a: Dictionary in antworten:
					texte.append(a["text"])
					pruefe(String(a["text"]).length() <= 40, wo + ": Antwort ist zu lang: " + String(a["text"]))
			for z in _ziele(n):
				pruefe(knoten.has(z), "%s springt ins Leere: %s" % [wo, z])
		var besucht := {}
		pruefe(_endet(knoten, d["start"], [], besucht), datei + " dreht sich im Kreis")
		pruefe(besucht.size() == knoten.size(), "%s: nicht erreichbar: %s" % [datei, knoten.keys().filter(func(k: String) -> bool: return not besucht.has(k))])
		for t: String in texte:
			pruefe(t.length() <= 90, datei + ": Satz ist zu lang: " + t)
			for wort in TABU:
				pruefe(not t.to_lower().contains(wort), "%s: „%s“ in: %s" % [datei, wort, t])
			for i in t.length():
				pruefe(schrift.has_char(t.unicode_at(i)), "%s: Zeichen „%s“ fehlt in der Schrift" % [datei, t[i]])


func _ziele(n: Dictionary) -> Array[String]:
	var aus: Array[String] = []
	for a: Dictionary in n.get("antworten", []):
		aus.append(a["weiter"])
	if n.has("schweigen"):
		aus.append(n["schweigen"]["weiter"])
	if n.has("weiter"):
		aus.append(n["weiter"])
	return aus


func _endet(knoten: Dictionary, k: String, weg: Array, besucht: Dictionary) -> bool:
	if k in weg:
		return false
	if besucht.has(k):
		return true
	besucht[k] = true
	for z in _ziele(knoten[k]):
		if not _endet(knoten, z, weg + [k], besucht):
			return false
	return true


## Spielt Gespräche wirklich durch: nur schweigen, Weglaufen und Zurückkommen, Springen bleibt gesperrt.
func _gespraeche() -> void:
	var raum: Node2D = (load("res://tests/testraum_dialog.tscn") as PackedScene).instantiate()
	add_child(raum)
	var held: Held = raum.get_node("Held")
	var npc: Npc = raum.get_node("Nachbarin")
	npc.set("gespraech", "")
	await _bilder(20)
	held.global_position.x = npc.global_position.x - 40.0
	var ende := [0]
	Dialog.beendet.connect(func(_n: String) -> void: ende[0] += 1)
	pruefe(Dialog.beginne("nachbarin", npc), "Gespräch beginnt nicht")
	pruefe(not Dialog.beginne("kehrer", npc), "zwei Gespräche laufen gleichzeitig")
	await _bis_antwort()
	pruefe(held.auswahl_offen, "Springen ist während der Auswahl nicht gesperrt")
	# Kein Zeitlimit: zehn Sekunden warten ändert nichts.
	await _bilder(600)
	pruefe(Dialog.offene_antworten() > 0, "die Auswahl verschwindet von selbst")
	var vorher: String = Dialog.get("_knoten")
	held.global_position.x = npc.global_position.x + 300.0
	await _bilder(30)
	pruefe(Dialog.pausiert and not held.auswahl_offen, "Weglaufen pausiert das Gespräch nicht")
	held.global_position.x = npc.global_position.x - 40.0
	await _bis_antwort()
	pruefe(Dialog.get("_knoten") == vorher, "nach der Rückkehr geht es nicht an derselben Stelle weiter")
	var runden := 0
	while Dialog.laeuft() and runden < 30:
		runden += 1
		await _bis_antwort()
		if Dialog.offene_antworten() > 0:
			await _druck("auswahl_hoch")
			pruefe(Dialog.gewaehlte_zeile() == Dialog.offene_antworten() - 1, "Schweigen ist nicht der letzte Eintrag")
			await _bilder(20)
			await _druck("bestaetigen")
	pruefe(ende[0] == 1 and not Dialog.laeuft(), "Gespräch endet nicht, wenn man nur schweigt")
	pruefe(not held.auswahl_offen, "Springen bleibt nach dem Gespräch gesperrt")
	# Weggelaufen und von jemand anderem angesprochen: Das erste Gespräch fängt später neu an.
	npc.set("gespraech", "nachbarin")
	held.global_position.x = npc.global_position.x - 40.0
	await _bilder(10)
	pruefe(Dialog.gespraech == "nachbarin" and npc.gesprochen, "die Nachbarin spricht den Helden nicht an")
	held.global_position.x = raum.get_node("Haendler").global_position.x - 30.0
	await _bilder(10)
	pruefe(Dialog.gespraech == "haendler" and not npc.gesprochen, "das abgebrochene Gespräch ist verloren")
	pruefe(ende[0] == 1, "ein abgebrochenes Gespräch gilt als beendet")
	Dialog.abbrechen()
	raum.queue_free()
	await _bilder(3)


func _bis_antwort() -> void:
	for i in 1800:
		if Dialog.offene_antworten() > 0 or not Dialog.laeuft():
			return
		await get_tree().physics_frame


func _druck(aktion: String) -> void:
	Input.action_press(aktion)
	await _bilder(2)
	Input.action_release(aktion)
	await _bilder(2)


## „Von vorn“ am Ende führt zurück in den Wald, und alles ist wie am Anfang.
func _neustart() -> void:
	var haupt: Haupt = (load("res://spiel/haupt.tscn") as PackedScene).instantiate()
	haupt.start = "ende"
	add_child(haupt)
	Spielstand.frei = true
	Spielstand.verletzung = 0.3
	await _bilder(330)
	await _druck("bestaetigen")
	await _bilder(200)
	pruefe(haupt.aktueller_name == "wald", "„Von vorn“ führt nicht in den Wald, sondern nach: " + haupt.aktueller_name)
	pruefe(not Spielstand.frei and Spielstand.verletzung == 0.0, "der Spielstand wird nicht zurückgesetzt")
	var held := get_tree().get_first_node_in_group("held") as Held
	pruefe(held != null and held.faden != null and held.faden.sichtbarkeit == 0.0, "der Faden des Helden ist am Anfang nicht unsichtbar")
	haupt.queue_free()
	await _bilder(3)


## Alle drei Störungen wirken auf alle zugleich, und danach läuft alles weiter.
func _stoerungen() -> void:
	Spielstand.frei = true
	var stadt: Gebiet = (load("res://gebiete/stadt.tscn") as PackedScene).instantiate()
	add_child(stadt)
	var s: Stoerungen = stadt.get_node("Stoerungen")
	var alle: Array[Npc] = []
	for b in get_tree().get_nodes_in_group("bewohner"):
		alle.append(b as Npc)
	await _bilder(40)
	var haeuser := stadt.get_node("Welt").find_children("Haus*", "Sprite2D", false)
	var mit_licht := haeuser.filter(func(h: Node) -> bool: return h.get_child_count() > 0)
	pruefe(mit_licht.size() == haeuser.size() - 1, "nur das eigene Haus bleibt ohne zweite Fensterebene, hier aber: %d von %d" % [mit_licht.size(), haeuser.size()])
	pruefe(mit_licht.all(func(h: Node) -> bool: return not (h.get_child(0) as Sprite2D).visible), "Fenster sind schon vorher an")
	s.ausloesen("fenster")
	pruefe(mit_licht.all(func(h: Node) -> bool: return (h.get_child(0) as Sprite2D).visible), "nicht alle Fenster gehen im selben Moment an")

	s.ausloesen("stillstand")
	var vorher := alle.map(func(n: Npc) -> Array: return [n.global_position, n.koerper.frame, n.faden.punkte().duplicate()])
	await _bilder(60)
	var nachher := alle.map(func(n: Npc) -> Array: return [n.global_position, n.koerper.frame, n.faden.punkte().duplicate()])
	pruefe(vorher == nachher, "beim Stillstand bewegt sich noch jemand")
	await _bilder(60)
	pruefe(alle.all(func(n: Npc) -> bool: return n.koerper.is_playing() and n.faden.is_physics_processing()), "nach dem Stillstand geht es nicht weiter")

	s.ausloesen("takt")
	var gehende := alle.filter(func(n: Npc) -> bool: return n.unterwegs())
	pruefe(gehende.size() >= 5, "zu wenige Passanten: %d" % gehende.size())
	for i in 60:
		await _bilder(2)
		var bilder := {}
		for n: Npc in gehende:
			bilder[n.koerper.frame] = true
		pruefe(bilder.size() == 1, "die Passanten gehen nicht im gleichen Takt")
	stadt.queue_free()
	await _bilder(3)
	Spielstand.neu_beginnen()


## Der Wagen lässt sich schieben, ohne dass man sich festfährt, und ohne ihn kommt man nicht hoch.
func _viertel() -> void:
	Spielstand.frei = true
	var viertel: Gebiet = (load("res://gebiete/verfall.tscn") as PackedScene).instantiate()
	add_child(viertel)
	await _bilder(80)
	var held := viertel.held
	var wagen: Schiebbar = viertel.get_node("Welt/Wagen")
	var mauer := 1990.0
	# Gesund und mit Anlauf: Die Mauer allein ist zu hoch.
	held.global_position = Vector2(mauer - 8.0, 203.0)
	Input.action_press("rechts")
	for i in 6:
		Input.action_press("springen")
		await _bilder(24)
		Input.action_release("springen")
		await _bilder(24)
	pruefe(held.global_position.x < mauer and held.zustand == Held.Zustand.FREI, "die Mauer geht auch ohne Wagen")
	Input.action_release("rechts")
	# Von rechts nach links und wieder zurück: Er bleibt in seinen Grenzen, der Held kommt immer vorbei.
	Input.action_press("links")
	await _bilder(420)
	pruefe(is_equal_approx(wagen.global_position.x, wagen.von), "nach links geschoben steht er bei %.1f statt %.1f" % [wagen.global_position.x, wagen.von])
	pruefe(held.global_position.x > wagen.global_position.x, "der Held steckt im Wagen")
	Input.action_release("links")
	held.global_position = Vector2(wagen.von - 60.0, 203.0)
	Input.action_press("rechts")
	await _bilder(120)
	pruefe(held.schiebt and held.koerper.animation == &"schieben", "der Held schiebt nicht")
	await _bilder(420)
	pruefe(is_equal_approx(wagen.global_position.x, wagen.bis), "nach rechts geschoben steht er bei %.1f statt %.1f" % [wagen.global_position.x, wagen.bis])
	pruefe(not held.schiebt, "am Anschlag schiebt er weiter")
	# Verletzt wie auf dem Heimweg: über den Wagen und an der Mauer hoch.
	Spielstand.verletzung = 0.75
	for i in 12:
		if held.global_position.y < 130.0 and held.is_on_floor():
			break
		Input.action_press("springen")
		Input.action_press("hochziehen")
		await _bilder(26)
		Input.action_release("springen")
		await _bilder(20)
	pruefe(held.global_position.y < 130.0, "mit Wagen kommt der verletzte Held nicht auf die Mauer")
	Input.action_release("rechts")
	Input.action_release("hochziehen")
	viertel.queue_free()
	await _bilder(3)
	Spielstand.neu_beginnen()


## Erzählt der Held, woher er kommt, geht der alte Mann auf Abstand und dreht sich weg.
func _ausweichen() -> void:
	var raum: Node2D = (load("res://tests/testraum_dialog.tscn") as PackedScene).instantiate()
	add_child(raum)
	var held: Held = raum.get_node("Held")
	var npc: Npc = raum.get_node("Nachbarin")
	npc.gespraech = "alter_mann"
	await _bilder(5)
	held.global_position.x = npc.global_position.x - 50.0
	var vorher := npc.global_position.x
	await _bilder(5)
	await _bis_antwort()
	pruefe(Dialog.gespraech == "alter_mann" and npc.global_position.x == vorher, "er weicht schon aus, bevor der Held etwas sagt")
	await _bilder(20)
	await _druck("bestaetigen")
	await _bilder(20)
	await _bis_antwort()
	pruefe(npc.global_position.x > vorher + 20.0, "er weicht nicht aus")
	pruefe(not npc.koerper.flip_h, "er wendet sich nicht ab")
	Dialog.abbrechen()
	raum.queue_free()
	await _bilder(3)
	Spielstand.neu_beginnen()
