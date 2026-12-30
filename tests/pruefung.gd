extends Node
## Automatische Prüfungen ohne Bild. Start:
## godot --headless --path . --fixed-fps 60 res://tests/pruefung.tscn
## Mit --saat=1000 fällt beim Lauern der Zufall anders aus.
## Nur einzelne Teile, zum Beispiel:  ... res://tests/pruefung.tscn -- --nur=dialoge,stadtrand

var _fehler := 0
var _anzahl := 0
var _grundsaat := 0
var _sumpf: PruefungSumpf
var _versunken: PruefungVersunken
var _gebirge: PruefungGebirge
var _tal: PruefungTal


func _ready() -> void:
	Spielstand.datei = ""
	var teile := {
		"eingaben": _eingaben, "faden": _faden, "dialoge": _dialoge, "gespraeche": _gespraeche, "stoerungen": _stoerungen,
		"viertel": _viertel, "ausweichen": _ausweichen, "ohne_fuehrung": _ohne_fuehrung, "stadtrand": _stadtrand,
		"neubau": _neubau, "neustart": _neustart, "rennen": _rennen, "wald": _wald, "kabel": _kabel, "bus": _bus,
		"lauern": _lauern, "keller": _keller, "steg": _steg, "last": _last,
		"am_faden": _am_faden, "strasse": _strasse, "tuer": _tuer, "vogel": _vogel, "bewirken": _bewirken, "fenster": _fenster,
		"gefuehl": _gefuehl, "titel": _titel, "katze": _katze, "glocke": _glocke, "zweiter_abend": _zweiter_abend, "spuren": _spuren,
		"hinueber": _hinueber, "wiese": _wiese, "pferde": _pferde, "sturm": _sturm, "see": _see,
		"aufbruch": _aufbruch, "jagd": _jagd, "forst": _forst, "zu_zweit": _zu_zweit, "schulter": _schulter, "weich": _weich,
		"rudel": _rudel, "beute": _beute, "schlafen": _schlafen, "nacht_draussen": _nacht_draussen,
		"weglocken": _weglocken, "weiterspielen": _weiterspielen, "spielstaende": _spielstaende,
		"jaeger": _jaeger, "licht": _licht, "stock": _stock, "stockwerke": _stockwerke, "hundejagd": _hundejagd,
		"klang": _klang, "menue": _menue, "gedanken": _gedanken,
		"kasten": _kasten, "haende": _haende, "lager": _lager, "wohnung": _wohnung, "daheim": _daheim, "zuwerfen": _zuwerfen, "stadthund": _stadthund, "blumentopf": _blumentopf, "ball_halten": _ball_halten, "mitnehmen": _mitnehmen, "wissen": _wissen, "mulmig": _mulmig, "von_selbst": _von_selbst,
		"traeume": _traeume, "traeume_faul": _traeume_faul, "traumregeln": _traumregeln, "traumort": _traumort, "traumfolge": _traumfolge, "buch": _buch,
		"menuebuch": _menuebuch, "automat": _automat, "schlange": _schlange, "rauch": _rauch, "raten": _raten,
	}
	_sumpf = PruefungSumpf.new(self)
	teile.merge(_sumpf.teile())
	_versunken = PruefungVersunken.new(self)
	teile.merge(_versunken.teile())
	_gebirge = PruefungGebirge.new(self)
	teile.merge(_gebirge.teile())
	_tal = PruefungTal.new(self)
	teile.merge(_tal.teile())
	var nur: PackedStringArray = []
	for a in OS.get_cmdline_user_args():
		if a.begins_with("--nur="):
			nur = a.trim_prefix("--nur=").split(",")
		elif a.begins_with("--saat="):
			_grundsaat = int(a.trim_prefix("--saat="))
	for teil: String in teile:
		if nur.is_empty() or teil in nur:
			await (teile[teil] as Callable).call()
	print("%d Prüfungen, %d Fehler" % [_anzahl, _fehler])
	await Klang.still()
	get_tree().quit(1 if _fehler > 0 else 0)


func pruefe(bedingung: bool, was: String) -> void:
	_anzahl += 1
	if not bedingung:
		_fehler += 1
		printerr("FEHLER: " + was)


## E benutzt alles, und jede Aktion braucht Tastatur und Gamepad, und echte Ereignisse müssen sie auslösen.
func _eingaben() -> void:
	var e_taste := InputEventKey.new()
	e_taste.physical_keycode = KEY_E
	e_taste.pressed = true
	pruefe(e_taste.is_action_pressed("hochziehen"), "E benutzt nichts")
	for aktion: String in ["links", "rechts", "springen", "ducken", "hochziehen", "auswahl_hoch", "auswahl_runter", "bestaetigen", "pause", "menue_hoch", "menue_runter", "menue_links", "menue_rechts", "menue_ok"]:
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
	var schrift := (load("res://ui/thema.tres") as Theme).default_font
	var dateien := DirAccess.get_files_at("res://daten/dialoge")
	pruefe(dateien.size() > 0, "keine Dialoge gefunden")
	for datei in dateien:
		var d: Dictionary = Dialog.lies(datei.get_basename())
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
			pruefe((n["saetze"] as Array).size() >= 2 or n.get("fest", false), wo + " hat keine zweite Fassung")
			texte.append_array(n["saetze"])
			if n.has("antworten"):
				var antworten: Array = n["antworten"]
				# Was er erst weiß, wenn er schon einmal da war, steht an der Stelle einer anderen Antwort.
				var immer := antworten.filter(func(a: Dictionary) -> bool: return not a.has("kennt"))
				var dazu := antworten.filter(func(a: Dictionary) -> bool: return a.has("kennt") and not a.has("statt"))
				pruefe(immer.size() >= 2 and immer.size() + dazu.size() <= 3, wo + ": zwei oder drei Antworten erwartet")
				for a: Dictionary in antworten:
					if a.has("kennt"):
						pruefe(knoten.has(a["kennt"]), "%s kennt etwas, das es nicht gibt: %s" % [wo, a["kennt"]])
						var weicht: String = a.get("statt", "")
						pruefe(weicht.is_empty() or immer.any(func(b: Dictionary) -> bool: return b["text"] == weicht), "%s ersetzt eine Antwort, die es nicht gibt: %s" % [wo, weicht])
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


	# Auf den Sturz gibt es genau eine Antwort, danach geht es um Alltägliches.
	var nachbarin: Dictionary = Dialog.lies("nachbarin")["knoten"]
	var wege: Array[String] = []
	for k: String in nachbarin:
		for a: Dictionary in nachbarin[k].get("antworten", []):
			if a["text"] == "Ich bin gestürzt.":
				wege.append(a["weiter"])
	pruefe(wege == (["sturz"] as Array[String]), "die Hauptperson kann der Nachbarin nicht vom Sturz erzählen")
	pruefe(nachbarin["sturz"]["saetze"] == ["Gestürzt? Du stehst doch."], "die Nachbarin antwortet anders auf den Sturz")
	pruefe(nachbarin["sturz"]["weiter"] == "kartoffeln", "nach dem Sturz kommt nichts Alltägliches")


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
	var hauptperson: Hauptperson = raum.get_node("Hauptperson")
	var npc: Npc = raum.get_node("Nachbarin")
	npc.set("gespraech", "")
	await _bilder(20)
	hauptperson.global_position.x = npc.global_position.x - 40.0
	var ende := [0]
	Dialog.beendet.connect(func(_n: String) -> void: ende[0] += 1)
	pruefe(Dialog.beginne("nachbarin", npc), "Gespräch beginnt nicht")
	pruefe(not Dialog.beginne("kehrer", npc), "zwei Gespräche laufen gleichzeitig")
	await _bis_antwort()
	pruefe(hauptperson.auswahl_offen, "Springen ist während der Auswahl nicht gesperrt")
	# Kein Zeitlimit: zehn Sekunden warten ändert nichts.
	await _bilder(600)
	pruefe(Dialog.offene_antworten() > 0, "die Auswahl verschwindet von selbst")
	var vorher: String = Dialog.knoten
	hauptperson.global_position.x = npc.global_position.x + 300.0
	await _bilder(30)
	pruefe(Dialog.pausiert and not hauptperson.auswahl_offen, "Weglaufen pausiert das Gespräch nicht")
	hauptperson.global_position.x = npc.global_position.x - 40.0
	await _bis_antwort()
	pruefe(Dialog.knoten == vorher, "nach der Rückkehr geht es nicht an derselben Stelle weiter")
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
	pruefe(not hauptperson.auswahl_offen, "Springen bleibt nach dem Gespräch gesperrt")
	# Weggelaufen und von jemand anderem angesprochen: Das erste Gespräch fängt später neu an.
	npc.set("gespraech", "nachbarin")
	hauptperson.global_position.x = npc.global_position.x - 40.0
	await _bilder(10)
	pruefe(Dialog.gespraech == "nachbarin" and npc.gesprochen, "die Nachbarin spricht die Hauptperson nicht an")
	hauptperson.global_position.x = raum.get_node("Haendler").global_position.x - 30.0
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


## Wie ein echter Tastendruck. Die Pause hört auf Ereignisse und fragt nicht ab.
func _ereignis(aktion: String) -> void:
	for an: bool in [true, false]:
		var e := InputEventAction.new()
		e.action = aktion
		e.pressed = an
		Input.parse_input_event(e)
		await _bilder(2)


## „Zum Startmenü“ am Ende führt zurück, und ein neues Spiel ist wie am Anfang.
func _neustart() -> void:
	var haupt: Haupt = (load("res://spiel/haupt.tscn") as PackedScene).instantiate()
	haupt.start = "ende"
	add_child(haupt)
	Spielstand.frei = true
	Spielstand.verletzung = 0.3
	await _bilder(330)
	await _druck("menue_ok")
	await _bilder(200)
	pruefe(haupt.aktueller_name == "titelbild" and (haupt.get_node("Menue") as Menue).visible, "„Zum Startmenü“ führt nach: " + haupt.aktueller_name)
	await _waehle(haupt, "Neues Spiel")
	await _bilder(200)
	pruefe(haupt.aktueller_name == "aufbruch", "„Neues Spiel“ führt nach: " + haupt.aktueller_name)
	pruefe(not Spielstand.frei and Spielstand.verletzung == 0.0, "der Spielstand wird nicht zurückgesetzt")
	var hauptperson := get_tree().get_first_node_in_group("hauptperson") as Hauptperson
	pruefe(hauptperson != null and hauptperson.faden != null and hauptperson.faden.sichtbarkeit == 1.0, "den Faden der Hauptperson sieht man am Anfang nicht")
	# Keine Taste zum Spielen darf ein Testsprung sein. A lag schon einmal auf der Terrasse.
	for k: Key in range(KEY_A, KEY_Z + 1) + [KEY_LEFT, KEY_RIGHT, KEY_UP, KEY_DOWN, KEY_SPACE, KEY_ENTER]:
		for an: bool in [true, false]:
			var e := InputEventKey.new()
			e.physical_keycode = k
			e.pressed = an
			Input.parse_input_event(e)
			await _bilder(2)
	await _bilder(200)
	pruefe(haupt.aktueller_name == "aufbruch", "eine Taste zum Spielen springt in ein anderes Gebiet: " + haupt.aktueller_name)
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
	var hauptperson := viertel.hauptperson
	var wagen: Schiebbar = viertel.get_node("Welt/Wagen")
	var mauer := 3550.0
	# Gesund und mit Anlauf: Die Mauer allein ist zu hoch.
	hauptperson.global_position = Vector2(mauer - 8.0, 203.0)
	Input.action_press("rechts")
	for i in 6:
		Input.action_press("springen")
		await _bilder(24)
		Input.action_release("springen")
		await _bilder(24)
	pruefe(hauptperson.global_position.x < mauer and hauptperson.zustand == Hauptperson.FREI, "die Mauer geht auch ohne Wagen")
	Input.action_release("rechts")
	# Von rechts nach links und wieder zurück: Er bleibt in seinen Grenzen, die Hauptperson kommt immer vorbei.
	Input.action_press("links")
	await _bilder(420)
	pruefe(is_equal_approx(wagen.global_position.x, wagen.von), "nach links geschoben steht er bei %.1f statt %.1f" % [wagen.global_position.x, wagen.von])
	pruefe(hauptperson.global_position.x > wagen.global_position.x, "die Hauptperson steckt im Wagen")
	Input.action_release("links")
	hauptperson.global_position = Vector2(wagen.von - 60.0, 203.0)
	Input.action_press("rechts")
	await _bilder(120)
	pruefe(hauptperson.schiebt and hauptperson.koerper.animation == &"schieben", "die Hauptperson schiebt nicht")
	await _bilder(420)
	pruefe(is_equal_approx(wagen.global_position.x, wagen.bis), "nach rechts geschoben steht er bei %.1f statt %.1f" % [wagen.global_position.x, wagen.bis])
	pruefe(not hauptperson.schiebt, "am Anschlag schiebt er weiter")
	# Verletzt wie auf dem Heimweg: über den Wagen und an der Mauer hoch.
	Spielstand.verletzung = 0.75
	for i in 12:
		if hauptperson.global_position.y < 130.0 and hauptperson.is_on_floor():
			break
		Input.action_press("springen")
		Input.action_press("hochziehen")
		await _bilder(26)
		Input.action_release("springen")
		await _bilder(20)
	pruefe(hauptperson.global_position.y < 130.0, "mit Wagen kommt der verletzte Hauptperson nicht auf die Mauer")
	Input.action_release("rechts")
	Input.action_release("hochziehen")
	viertel.queue_free()
	await _bilder(3)
	Spielstand.neu_beginnen()


## In der Stadt zeigt nichts den Weg: weder Kamera noch Licht noch Leute. Überall gibt es etwas zu entdecken.
func _ohne_fuehrung() -> void:
	Spielstand.frei = true
	var stadt: Gebiet = (load("res://gebiete/stadt.tscn") as PackedScene).instantiate()
	add_child(stadt)
	await _bilder(100)
	var hauptperson := stadt.hauptperson
	var anfang := hauptperson.global_position.x
	# Bei der Ankunft zieht keine Seite: erst ist niemand im Bild, dann kommt von links und rechts zugleich jemand.
	pruefe(_im_bild(stadt, -1) == 0 and _im_bild(stadt, 1) == 0, "bei der Ankunft steht schon jemand im Bild")
	await _bilder(330)
	pruefe(_im_bild(stadt, -1) == 1 and _im_bild(stadt, 1) == 1, "es kommt nur von einer Seite jemand")
	pruefe(anfang == 90.0 and hauptperson.steuerbar and hauptperson.automatik == 0.0, "die Hauptperson läuft am Anfang von selbst los")
	for richtung: int in [1, -1]:
		await _bilder(40)
		hauptperson.global_position.x = -500.0
		stadt.kamera.springen()
		var taste := "rechts" if richtung > 0 else "links"
		Input.action_press(taste)
		var voraus := -99.0
		for i in 150:
			await get_tree().physics_frame
			voraus = maxf(voraus, (stadt.kamera.global_position.x - hauptperson.global_position.x) * richtung)
		Input.action_release(taste)
		pruefe(voraus <= 1.0, "die Kamera schaut nach %s %.0f Punkte voraus" % [taste, voraus])
		pruefe(absf(hauptperson.global_position.x + 500.0) > 120.0, "nach %s geht es nicht weiter" % taste)
	# Gleich starke Laternen in gleichmäßigem Abstand, sonst kein Licht auf der Straße.
	var lampen: Array[float] = []
	var staerken := {}
	for l: Node in stadt.get_node("Welt").find_children("*", "Licht", true, false):
		if l.name == "Lichtschacht" or l.get_parent().name == "Lampe":
			continue
		var licht := l as Licht
		lampen.append(licht.global_position.x)
		staerken["%s %s" % [licht.farbe, licht.scale]] = true
	lampen.sort()
	pruefe(staerken.size() == 1, "die Lichter sind unterschiedlich stark")
	for i in range(1, lampen.size()):
		var weit := lampen[i] - lampen[i - 1]
		pruefe(weit > 540.0 and weit < 660.0, "zwischen zwei Laternen liegen %.0f Punkte" % weit)
	# In jedem Bildausschnitt liegt etwas, links wie rechts.
	var stellen: Array[float] = [stadt.links, 2976.0]
	for n in get_tree().get_nodes_in_group("entdeckung"):
		stellen.append((n as Node2D).global_position.x)
	for n: Node in stadt.get_node("Welt/Funde").get_children():
		stellen.append((n as Node2D).global_position.x)
	stellen.sort()
	for i in range(1, stellen.size()):
		pruefe(stellen[i] - stellen[i - 1] < 260.0, "zwischen %.0f und %.0f gibt es nichts zu entdecken" % [stellen[i - 1], stellen[i]])
	# Niemand schickt ihn irgendwohin.
	for b in get_tree().get_nodes_in_group("bewohner"):
		var gespraech: String = (b as Npc).gespraech
		if gespraech.is_empty():
			continue
		var knoten: Dictionary = Dialog.lies(gespraech)["knoten"]
		for k: String in knoten:
			for satz: String in knoten[k]["saetze"]:
				for wort: String in ["da lang", "geh rein", "geh mal", "komm mit", "nach rechts", "nach links", "treppe", "da drüben"]:
					pruefe(not satz.to_lower().contains(wort), "%s weist einen Weg: %s" % [gespraech, satz])
	# Der alte Mann geht seinen Weg, auch wenn die Hauptperson nicht kommt.
	hauptperson.global_position.x = 1700.0
	Spielstand.abende = 1
	Dialog.beendet.emit("nachbarin")
	await _bilder(480)
	pruefe((stadt.get_node("Figuren/AlterMann") as Node2D).global_position.x > 2450.0, "der alte Mann wartet auf die Hauptperson")
	# Auf die Bank setzt er sich nur, wenn man will.
	var treppe: Treppe = stadt.get_node("Welt/Treppe")
	hauptperson.global_position.x = 2416.0
	await _gehe(hauptperson, 2700.0, true)
	await _gehe(hauptperson, (stadt.get_node("Welt/BankOben") as Node2D).global_position.x - 4.0)
	await _bilder(600)
	pruefe(treppe.drauf and not (stadt.get_node("Ablauf") as Stadt).sitzt(), "die Hauptperson setzt sich von selbst")
	stadt.queue_free()
	await _bilder(3)
	# Am zweiten Abend ist das Törchen auf, auch ohne Gespräch.
	stadt = (load("res://gebiete/stadt.tscn") as PackedScene).instantiate()
	add_child(stadt)
	await _bilder(20)
	stadt.hauptperson.global_position = Vector2(2416.0, 200.0)
	await _gehe(stadt.hauptperson, 2700.0, true)
	pruefe(Spielstand.abende == 1 and stadt.hauptperson.global_position.y < 80.0, "am zweiten Abend kommt er nicht hoch")
	stadt.queue_free()
	await _bilder(3)
	Spielstand.neu_beginnen()


## Wie viele Leute links (-1) oder rechts (1) von der Hauptperson im Bild sind.
func _im_bild(stadt: Gebiet, seite: int) -> int:
	var anzahl := 0
	for b in get_tree().get_nodes_in_group("bewohner"):
		var weg := ((b as Node2D).global_position.x - stadt.hauptperson.global_position.x) * seite
		anzahl += int(weg > 0.0 and weg < 245.0)
	return anzahl


## Der Ball, das Kind und der alte Mann am Ende der Straße, danach die Treppe bis zur Bank.
func _stadtrand() -> void:
	Spielstand.frei = true
	var stadt: Gebiet = (load("res://gebiete/stadt.tscn") as PackedScene).instantiate()
	add_child(stadt)
	await _bilder(20)
	var hauptperson := stadt.hauptperson
	var kind: Npc = stadt.get_node("Figuren/Ballkind")
	var mann: Npc = stadt.get_node("Figuren/AlterMann")
	var ball: Ball = stadt.get_node("Figuren/Ball")
	var spiel: Ballspiel = stadt.get_node("Ballspiel")
	var treppe: Treppe = stadt.get_node("Welt/Treppe")
	var bank: Node2D = stadt.get_node("Welt/BankOben")
	# Vor dem Gespräch mit der Nachbarin ist die Treppe zu.
	hauptperson.global_position = Vector2(2150.0, 200.0)
	while not spiel.streckt_den_arm() and hauptperson.global_position.x < 2425.0:
		await _gehe(hauptperson, hauptperson.global_position.x + 20.0, true)
	var weiteste := kind.global_position.x
	await _gehe(hauptperson, 2430.0, true)
	pruefe(hauptperson.global_position.y > 199.0 and not treppe.offen, "die Treppe ist schon vor dem Gespräch offen")
	# Schon am ersten Abend macht der alte Mann nach dem Gespräch auf.
	Dialog.beendet.emit("nachbarin")
	await _bilder(60 * 2)
	pruefe(Spielstand.abende == 0 and treppe.offen, "nach dem Gespräch bleibt die Treppe zu")
	var umkehr: Array[float] = []
	var zuletzt := 0.0
	for i in 5400:
		await get_tree().physics_frame
		var x := mann.global_position.x
		if x < zuletzt and (umkehr.is_empty() or umkehr[-1] < 0.0):
			umkehr.append(zuletzt)
		elif x > zuletzt and not umkehr.is_empty() and umkehr[-1] > 0.0:
			umkehr.append(-zuletzt)
		zuletzt = x
		if umkehr.filter(func(u: float) -> bool: return u > 0.0).size() == 3:
			break
	umkehr = umkehr.filter(func(u: float) -> bool: return u > 0.0)
	var stufe := treppe.stufe_x(17)
	pruefe(umkehr.size() == 3 and umkehr.all(func(u: float) -> bool: return absf(u - stufe) < 1.0), "der alte Mann dreht nicht immer auf derselben Stufe um: %s statt %.0f" % [umkehr, stufe])
	pruefe(weiteste > spiel.grenze - 6.0 and weiteste < spiel.grenze + 2.0, "das Kind kommt bis %.0f statt %.0f" % [weiteste, spiel.grenze])
	pruefe(spiel.spielt_ohne_ball(), "das Kind spielt nicht weiter")
	pruefe(ball.ruht() and absf(ball.global_position.x - spiel.fundort) < 40.0, "der Ball liegt bei %.0f" % ball.global_position.x)
	# Hinter der Ecke, unter der Terrasse
	await _gehe(hauptperson, ball.global_position.x - 8.0)
	await _bilder(60)
	pruefe((stadt.get_node("Welt/Vorderwand") as Sprite2D).self_modulate.a == 0.0, "die Wand vor den Fundstücken bleibt zu")
	await _druck("hochziehen")
	pruefe(ball.getragen(), "die Hauptperson hebt den Ball nicht auf")
	await _gehe(hauptperson, 3100.0)
	pruefe(hauptperson.global_position.x < 2970.0 and hauptperson.global_position.y > 199.0, "der Durchgang hat kein Ende")
	# Zurück zum Kind
	await _gehe(hauptperson, kind.global_position.x + 12.0)
	pruefe(ball.getragen(), "der Ball geht unterwegs verloren")
	await _druck("hochziehen")
	var geschaut := false
	for i in 120:
		await get_tree().physics_frame
		geschaut = geschaut or spiel.schaut_hin()
	pruefe(geschaut and not ball.getragen(), "das Kind schaut den Ball nicht an")
	await _gehe(hauptperson, 2380.0)
	var ort := ball.global_position
	geschaut = false
	for i in 420:
		await get_tree().physics_frame
		geschaut = geschaut or (i > 240 and spiel.schaut_hin())
	pruefe(spiel.spielt_ohne_ball() and not geschaut, "das Kind spielt nach dem Hinschauen nicht ohne Ball weiter")
	pruefe(ball.global_position == ort and absf(ort.x - kind.global_position.x) < 40.0, "der Ball bleibt nicht neben dem Kind liegen")
	# Die Treppe hoch, einmal wieder ganz herunter und noch einmal hoch, dann auf die Bank
	await _gehe(hauptperson, 2700.0, true)
	pruefe(absf(hauptperson.global_position.y - 72.0) < 0.5, "oben steht die Hauptperson auf Höhe %.1f" % hauptperson.global_position.y)
	await _gehe(hauptperson, 2380.0)
	pruefe(hauptperson.global_position.y > 199.0 and not treppe.drauf, "unten steht die Hauptperson auf Höhe %.1f" % hauptperson.global_position.y)
	await _gehe(hauptperson, 2700.0, true)
	var enden: Array[String] = []
	stadt.weiter.connect(func(ziel: String, _f: Color, _a: float, _b: float) -> void: enden.append(ziel))
	await _gehe(hauptperson, bank.global_position.x - 6.0)
	await _druck("hochziehen")
	pruefe((stadt.get_node("Ablauf") as Stadt).sitzt(), "die Hauptperson setzt sich nicht")
	await _bilder(600)
	pruefe(hauptperson.koerper.animation == &"sitzen" and stadt.kamera.zoom.x < 0.95, "die Kamera fährt nicht zurück")
	await _bilder(900)
	pruefe(is_equal_approx(stadt.kamera.zoom.x, 0.32) and enden == (["titel"] as Array[String]), "die Totale endet nicht: Zoom %.2f, %s" % [stadt.kamera.zoom.x, enden])
	stadt.queue_free()
	await _bilder(3)
	Spielstand.neu_beginnen()


## Der Aufzug, die Laternen und die Tageszeit im neuen Viertel.
func _neubau() -> void:
	Spielstand.frei = true
	var gebiet: Gebiet = (load("res://gebiete/neubau.tscn") as PackedScene).instantiate()
	add_child(gebiet)
	await _bilder(90)
	var hauptperson := gebiet.hauptperson
	var aufzug: Aufzug = gebiet.get_node("Welt/Aufzug")
	var ablauf: Neubau = gebiet.get_node("Ablauf")
	var mitte := aufzug.global_position.x
	pruefe(gebiet.find_children("*", "Npc", true, false).is_empty(), "im neuen Viertel ist jemand")
	pruefe(gebiet.find_children("*", "Faden", true, false).size() <= 1, "im neuen Viertel hängt ein fremder Faden")
	# Mit einem Stein ruckt der Aufzug nur und kommt zurück.
	hauptperson.global_position = Vector2(mitte, 199.0)
	await _bilder(20)
	pruefe(aufzug.auf_der_buehne() and aufzug.steine_im_korb() == 1, "die Hauptperson steht nicht auf der Bühne")
	await _druck("hochziehen")
	var hoch := 0.0
	for i in 180:
		await get_tree().physics_frame
		hoch = maxf(hoch, aufzug.stand)
	pruefe(hoch > 2.0 and hoch < 20.0 and aufzug.stand == 0.0, "mit einem Stein steigt der Aufzug bis %.0f und bleibt bei %.0f" % [hoch, aufzug.stand])
	# Von dort kommt er ohne Hilfe wieder auf das Podest.
	await _hinauf(hauptperson, mitte - 65.0)
	pruefe(hauptperson.global_position.x < mitte - 50.0 and hauptperson.global_position.y < 170.0, "er kommt nicht aus dem Schacht, x=%.0f y=%.0f" % [hauptperson.global_position.x, hauptperson.global_position.y])
	var stein := aufzug.naechster_stein().x
	await _gehe(hauptperson, stein)
	await _hin(hauptperson, stein)
	await _druck("hochziehen")
	await _bilder(5)
	pruefe(aufzug.traegt_stein(), "er hebt den Stein auf dem Podest nicht auf")
	# Wirft er ihn in den Schacht, ist er nicht verloren.
	await _gehe(hauptperson, mitte)
	await _hin(hauptperson, mitte)
	await _druck("hochziehen")
	await _bilder(40)
	pruefe(not aufzug.traegt_stein() and absf(aufzug.naechster_stein().x - hauptperson.global_position.x) < 12.0, "der abgelegte Stein ist weg")
	await _druck("hochziehen")
	await _bilder(5)
	pruefe(aufzug.traegt_stein(), "er hebt den Stein im Schacht nicht wieder auf")
	await _hinauf(hauptperson, mitte - 58.0)
	await _hin(hauptperson, mitte - 52.0)
	await _druck("hochziehen")
	await _bilder(5)
	pruefe(aufzug.steine_im_korb() == 2, "der Stein landet nicht im Korb")
	await _gehe(hauptperson, aufzug.naechster_stein().x)
	await _hin(hauptperson, aufzug.naechster_stein().x)
	await _druck("hochziehen")
	await _gehe(hauptperson, mitte - 52.0)
	await _hin(hauptperson, mitte - 52.0)
	await _druck("hochziehen")
	await _bilder(5)
	pruefe(aufzug.steine_im_korb() == 3, "es sind %d Steine im Korb" % aufzug.steine_im_korb())
	await _gehe(hauptperson, mitte)
	await _hin(hauptperson, mitte)
	await _druck("hochziehen")
	for i in 600:
		await get_tree().physics_frame
		if aufzug.stand >= aufzug.hoehe:
			break
	await _bilder(10)
	pruefe(aufzug.stand == aufzug.hoehe and aufzug.auf_der_buehne() and hauptperson.global_position.y < 80.0, "der Aufzug bringt ihn nicht hinauf")
	# Und wieder hinunter.
	await _druck("hochziehen")
	for i in 600:
		await get_tree().physics_frame
		if aufzug.stand <= 0.0:
			break
	await _bilder(10)
	pruefe(aufzug.stand == 0.0 and hauptperson.global_position.y > 195.0, "der Aufzug bringt ihn nicht wieder hinunter")
	# Springt er unterwegs ab, holt er die Bühne von unten zurück.
	await _druck("hochziehen")
	await _bilder(30)
	hauptperson.global_position = Vector2(mitte - 30.0, 199.0)
	await _bilder(420)
	pruefe(aufzug.stand == aufzug.hoehe and hauptperson.global_position.y > 195.0, "der Aufzug fährt nicht allein weiter")
	await _gehe(hauptperson, mitte)
	await _druck("hochziehen")
	for i in 420:
		await get_tree().physics_frame
	pruefe(aufzug.stand == 0.0 and aufzug.auf_der_buehne(), "der Aufzug lässt sich von unten nicht holen: Stand %.0f, Hauptperson %s" % [aufzug.stand, hauptperson.global_position])
	# Es wird nur später, auch wenn er umkehrt.
	var zeit := ablauf.tageszeit()
	hauptperson.global_position = Vector2(300.0, 199.0)
	await _bilder(10)
	pruefe(ablauf.tageszeit() >= zeit, "die Zeit läuft rückwärts")
	var lampen := get_tree().get_nodes_in_group("lampe")
	pruefe(lampen.size() >= 5 and lampen.all(func(l: Strassenlampe) -> bool: return l.hell() == 0.0), "Laternen brennen schon vor dem Schaltkasten")
	var kasten: Kleinigkeit = gebiet.get_node("Welt/Schaltkasten")
	hauptperson.global_position = Vector2(kasten.global_position.x, 199.0)
	await _bilder(20)
	await _druck("hochziehen")
	await _bilder(600)
	var heil := lampen.filter(func(l: Strassenlampe) -> bool: return l.hell() > 0.0).size()
	pruefe(heil >= lampen.size() - 1, "nur %d von %d Laternen gehen an" % [heil, lampen.size()])
	gebiet.queue_free()
	await _bilder(3)
	Spielstand.neu_beginnen()


## Springt an eine Kante und zieht sich hoch, bis diese Stelle erreicht ist.
func _hinauf(hauptperson: Hauptperson, x: float) -> void:
	var richtung := "rechts" if x > hauptperson.global_position.x else "links"
	Input.action_press(richtung)
	for i in 900:
		await get_tree().physics_frame
		if i % 40 == 0 or hauptperson.zustand == Hauptperson.HAENGT and i % 10 == 0:
			Input.action_press("springen")
		elif i % 10 == 5:
			Input.action_release("springen")
		if (hauptperson.global_position.x >= x) == (richtung == "rechts") and hauptperson.zustand == Hauptperson.FREI:
			break
	Input.action_release("springen")
	Input.action_release(richtung)
	await _bilder(40)


## Stellt sich in kleinen Schritten genau an eine Stelle.
func _hin(hauptperson: Hauptperson, x: float) -> void:
	for i in 40:
		if absf(hauptperson.global_position.x - x) < 5.0:
			break
		var richtung := "rechts" if x > hauptperson.global_position.x else "links"
		Input.action_press(richtung)
		await _bilder(3)
		Input.action_release(richtung)
		await _bilder(8)


## Läuft bis zu dieser Stelle, wenn nichts im Weg ist.
func _gehe(hauptperson: Hauptperson, x: float, hoch := false) -> void:
	var richtung := "rechts" if x > hauptperson.global_position.x else "links"
	Input.action_press(richtung)
	if hoch:
		Input.action_press("hochziehen")
	for i in 900:
		await get_tree().physics_frame
		if (hauptperson.global_position.x >= x) == (richtung == "rechts"):
			break
	Input.action_release(richtung)
	Input.action_release("hochziehen")
	await _bilder(12)


## Erzählt die Hauptperson, woher sie kommt, geht der alte Mann auf Abstand und dreht sich weg.
func _ausweichen() -> void:
	var raum: Node2D = (load("res://tests/testraum_dialog.tscn") as PackedScene).instantiate()
	add_child(raum)
	var hauptperson: Hauptperson = raum.get_node("Hauptperson")
	var npc: Npc = raum.get_node("Nachbarin")
	npc.gespraech = "alter_mann"
	await _bilder(5)
	hauptperson.global_position.x = npc.global_position.x - 50.0
	var vorher := npc.global_position.x
	await _bilder(5)
	await _bis_antwort()
	pruefe(Dialog.gespraech == "alter_mann" and npc.global_position.x == vorher, "er weicht schon aus, bevor die Hauptperson etwas sagt")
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


func _oeffne(name: String, verletzung := 0.0) -> Gebiet:
	Spielstand.neu_beginnen()
	Spielstand.frei = name not in ["aufbruch", "wald"]
	Spielstand.verletzung = verletzung
	var gebiet: Gebiet = (load("res://gebiete/%s.tscn" % name) as PackedScene).instantiate()
	add_child(gebiet)
	await _bilder(90)
	return gebiet


func _zu(gebiet: Gebiet) -> void:
	for a: String in ["links", "rechts", "springen", "ducken", "hochziehen"]:
		Input.action_release(a)
	gebiet.queue_free()
	await _bilder(3)
	Spielstand.neu_beginnen()


func _stelle(hauptperson: Hauptperson, x: float, y: float) -> void:
	hauptperson.global_position = Vector2(x, y)
	hauptperson.velocity = Vector2.ZERO
	await _bilder(12)


## Hält eine Aktion so viele Bilder lang.
func _halte(aktion: String, bilder: int) -> void:
	Input.action_press(aktion)
	await _bilder(bilder)
	Input.action_release(aktion)


## Er rennt nur gesund, und nur, wenn er eine Weile läuft. Eine Dose fliegt im Bogen und bleibt liegen.
func _rennen() -> void:
	for fall: Array in [[0.0, 100.0, 125.0], [0.6, 30.0, 70.0]]:
		var gebiet := await _oeffne("haeuser", fall[0])
		var hauptperson := gebiet.hauptperson
		await _stelle(hauptperson, 80.0, 200.0)
		Input.action_press("rechts")
		await _bilder(20)
		var anfang := hauptperson.velocity.x
		await _bilder(110)
		pruefe(anfang < 80.0, "er rennt sofort los")
		pruefe(hauptperson.velocity.x > fall[1] and hauptperson.velocity.x < fall[2], "bei Verletzung %.1f läuft er mit %.0f" % [fall[0], hauptperson.velocity.x])
		pruefe(hauptperson.rennt() == (fall[0] == 0.0), "rennt() stimmt nicht")
		Input.action_release("rechts")
		await _bilder(30)
		if fall[0] == 0.0:
			var dose: Wurfding = gebiet.get_node("Welt/Dose1")
			await _stelle(hauptperson, dose.global_position.x, 202.0)
			await _druck("hochziehen")
			await _bilder(4)
			pruefe(dose.getragen() and hauptperson.haende_voll, "er hebt die Dose nicht auf")
			var von := dose.global_position
			await _druck("hochziehen")
			var hoch := 0.0
			for i in 120:
				await get_tree().physics_frame
				hoch = maxf(hoch, von.y - dose.global_position.y)
			pruefe(not dose.fliegt() and not hauptperson.haende_voll, "die Dose bleibt nicht liegen")
			pruefe(hoch > 20.0 and absf(dose.global_position.x - von.x) > 60.0, "die Dose fliegt nur %.0f weit und %.0f hoch" % [dose.global_position.x - von.x, hoch])
			# Geduckt legt er sie nur hin.
			await _stelle(hauptperson, dose.global_position.x, 202.0)
			await _druck("hochziehen")
			await _bilder(4)
			Input.action_press("ducken")
			await _bilder(12)
			await _druck("hochziehen")
			await _bilder(40)
			pruefe(not dose.getragen() and absf(dose.global_position.x - hauptperson.global_position.x) < 24.0, "geduckt legt er die Dose nicht hin")
			# Ein tiefer Fall wirft ihn nicht um, er geht nur in die Knie.
			Input.action_release("ducken")
			hauptperson.global_position = Vector2(700.0, 90.0)
			await _bilder(60)
			var steht := hauptperson.zustand == Hauptperson.FREI and hauptperson.is_on_floor()
			await _bilder(40)
			Input.action_press("rechts")
			await _bilder(20)
			pruefe(steht and hauptperson.velocity.x > 50.0, "nach einem tiefen Fall geht es nicht weiter")
		await _zu(gebiet)


## Springt an der Stelle und sagt, wie hoch und wie weit er kommt.
func _sprung(hauptperson: Hauptperson, x: float, laufend := false) -> Vector2:
	await _stelle(hauptperson, x, 200.0)
	if laufend:
		Input.action_press("rechts")
		await _bilder(25)
	var von := hauptperson.global_position
	var hoch := 0.0
	Input.action_press("springen")
	for i in 90:
		await get_tree().physics_frame
		hoch = maxf(hoch, von.y - hauptperson.global_position.y)
		if i > 10 and hauptperson.is_on_floor():
			break
	var weit := hauptperson.global_position.x - von.x
	Input.action_release("springen")
	Input.action_release("rechts")
	await _bilder(20)
	return Vector2(weit, hoch)


## Springen, Bremsen, kleine Gesten. An der Sprunghöhe und Sprungweite hängen alle Strecken.
func _gefuehl() -> void:
	var gebiet := await _oeffne("haeuser")
	var hauptperson := gebiet.hauptperson
	var koerper: AnimatedSprite2D = hauptperson.get_node("Koerper")
	var frei := await _sprung(hauptperson, 60.0)
	var lauf := await _sprung(hauptperson, 60.0, true)
	print("Sprung: %.1f hoch, im Laufen %.1f weit" % [frei.y, lauf.x])
	# Über ihm hängt etwas. Streift er es knapp, kommt er vorbei, sitzt es richtig über ihm, nicht.
	var form: CollisionShape2D = hauptperson.find_children("*", "CollisionShape2D", true, false)[0]
	var halb := form.shape.get_rect().size.x / 2.0
	for fall: Array in [[3.0, true], [9.0, false]]:
		for seite: float in [1.0, -1.0]:
			var ding := StaticBody2D.new()
			var kante := CollisionShape2D.new()
			var kasten := RectangleShape2D.new()
			kasten.size = Vector2(30.0, 10.0)
			kante.shape = kasten
			ding.collision_layer = hauptperson.collision_mask
			ding.add_child(kante)
			gebiet.get_node("Welt").add_child(ding)
			await _stelle(hauptperson, 60.0, 200.0)
			ding.global_position = hauptperson.global_position + Vector2(seite * (halb + 15.0 - fall[0]), -46.0)
			await _bilder(2)
			var sprung := await _sprung(hauptperson, 60.0)
			pruefe((sprung.y > frei.y - 2.0) == fall[1], "%.0f Pixel unter einer Ecke springt er %.1f hoch" % [fall[0], sprung.y])
			ding.queue_free()
			await _bilder(2)
	# Aus dem Rennen heraus bremst er.
	await _stelle(hauptperson, 60.0, 200.0)
	await _halte("rechts", 110)
	await _bilder(4)
	pruefe(koerper.animation == &"bremsen", "aus dem Rennen bremst er nicht, sondern: %s" % koerper.animation)
	await _bilder(40)
	pruefe(koerper.animation != &"bremsen" and absf(hauptperson.velocity.x) < 1.0, "er hört nicht auf zu bremsen")
	# Steht er lange da, tut er eine Kleinigkeit, und beim ersten Schritt ist sie vorbei.
	var geste := &""
	for i in 1200:
		await get_tree().physics_frame
		if koerper.animation in [&"umsehen", &"kragen_richten"]:
			geste = koerper.animation
			break
	pruefe(geste != &"", "er steht nur da")
	await _halte("rechts", 12)
	pruefe(koerper.animation not in [&"umsehen", &"kragen_richten"], "die Geste hält ihn auf")
	pruefe(absf(frei.y - 35.5) < 1.0, "er springt %.1f hoch" % frei.y)
	pruefe(absf(lauf.x - 54.6) < 2.0, "er springt %.1f weit" % lauf.x)
	await _zu(gebiet)


## Acht Buchstaben, jeder an einem roten Faden. Beim ersten Mal reißt einer, am Schluss fehlt er im Wort.
func _titel() -> void:
	for einstieg: String in ["mitte", "schluss"]:
		var bild: Node = (load("res://ui/ende.tscn") as PackedScene).instantiate()
		bild.set("einstieg", einstieg)
		add_child(bild)
		await _bilder(60)
		var buchstaben := bild.get_node("Titel").get_children()
		var faeden: Array[Faden] = []
		for b: Sprite2D in buchstaben:
			pruefe(b.modulate == Color.WHITE, "die Schriftfarbe färbt den Faden")
			for f in b.find_children("*", "Faden", true, false):
				faeden.append(f)
		pruefe(buchstaben.size() == 8, "der Titel hat %d Buchstaben" % buchstaben.size())
		pruefe(faeden.size() == (8 if einstieg == "mitte" else 7), "am Titel hängen %d Fäden" % faeden.size())
		pruefe(not faeden.any(func(f: Faden) -> bool: return f.gerissen), "ein Faden ist von Anfang an gerissen")
		if einstieg == "mitte":
			var loses: Sprite2D = buchstaben[4]
			var hoehe := loses.position.y
			await _bilder(180)
			pruefe(faeden.filter(func(f: Faden) -> bool: return f.gerissen).size() == 1 and faeden[4].gerissen, "am Titel reißt nicht genau der eine Faden")
			pruefe(is_equal_approx(loses.position.y, hoehe + 7.0), "der lose Buchstabe rutscht nicht ab")
		bild.queue_free()
		await _bilder(3)
	Spielstand.neu_beginnen()


## Der Stamm trägt, bis er drüben ist. Aus der Schlucht kommt er nach beiden Seiten. Was ihn aufhält, gibt nach.
func _wald() -> void:
	var gebiet := await _oeffne("wald")
	var hauptperson := gebiet.hauptperson
	gebiet.get_node("Figuren/Katze").queue_free()
	var stamm: Bruch = gebiet.get_node("Welt/Bruecke")
	await _stelle(hauptperson, 2311.0, 246.0)
	pruefe(hauptperson.global_position.y > 240.0 and not stamm.gebrochen, "unter dem Stamm ist kein Platz")
	await _stelle(hauptperson, 2240.0, 196.0)
	await _bilder(300)
	pruefe(not stamm.gebrochen and hauptperson.global_position.y < 200.0, "der Stamm bricht unter ihm")
	await _gehe(hauptperson, 2430.0)
	await _bilder(20)
	pruefe(stamm.gebrochen and hauptperson.global_position.y < 200.0, "der Stamm bricht nicht hinter ihm")
	await _stelle(hauptperson, 2311.0, 246.0)
	await _hinauf(hauptperson, 2210.0)
	pruefe(hauptperson.global_position.y < 200.0, "nach links kommt er nicht aus der Schlucht: %s" % hauptperson.global_position)
	await _stelle(hauptperson, 2311.0, 246.0)
	await _hinauf(hauptperson, 2412.0)
	pruefe(hauptperson.global_position.y < 200.0, "nach rechts kommt er nicht aus der Schlucht: %s" % hauptperson.global_position)
	for i in [1, 2, 3]:
		var stelle: Zerren = gebiet.get_node("Welt/Zerren%d" % i)
		var x := stelle.global_position.x
		await _stelle(hauptperson, x - 40.0, stelle.global_position.y)
		Input.action_press("rechts")
		var laengste := 0
		var steht := 0
		for b in 420:
			await get_tree().physics_frame
			steht = steht + 1 if hauptperson.velocity.x < 26.0 else 0
			laengste = maxi(laengste, steht)
			if hauptperson.global_position.x > x + 60.0:
				break
		Input.action_release("rechts")
		pruefe(laengste > 25, "an Stelle %d hält ihn nichts auf" % i)
		pruefe(hauptperson.global_position.x > x + 58.0 and hauptperson.gebremst == 1.0, "an Stelle %d kommt er nicht frei" % i)
	await _zu(gebiet)


## Das Kabel stößt ihn zurück. In der Pause kommt er durch, auch mit dem schlimmen Bein, und eine Dose schaltet es ab.
func _kabel() -> void:
	var gebiet := await _oeffne("verfall", 0.75)
	var hauptperson := gebiet.hauptperson
	var strom: Takt = gebiet.get_node("Welt/Strom")
	var mitte := strom.global_position.x
	await _stelle(hauptperson, mitte, 202.0)
	var getroffen := 0
	for i in 420:
		await get_tree().physics_frame
		if hauptperson.zustand == Hauptperson.GESTOSSEN:
			getroffen += 1
		elif getroffen > 0:
			break
	pruefe(getroffen > 0, "das Kabel tut ihm nichts")
	await _bilder(20)
	pruefe(hauptperson.zustand == Hauptperson.FREI and absf(hauptperson.global_position.x - mitte) < 120.0, "nach dem Schlag geht es nicht weiter")
	var wo := strom.von_bis()
	await _stelle(hauptperson, wo.x - 12.0, 200.0)
	for i in 600:
		await get_tree().physics_frame
		if not strom.gefaehrlich() and strom.bis_dahin() > 3.6:
			break
	Input.action_press("rechts")
	var heil := true
	for i in 260:
		await get_tree().physics_frame
		heil = heil and hauptperson.zustand == Hauptperson.FREI
		if hauptperson.global_position.x > wo.y + 6.0:
			break
	Input.action_release("rechts")
	pruefe(heil and hauptperson.global_position.x > wo.y, "in der Pause kommt er mit dem schlimmen Bein nicht durch")
	var kasten: Sicherung = gebiet.get_node("Welt/Kasten")
	var dose: Wurfding = gebiet.get_node("Welt/Dose1")
	await _stelle(hauptperson, dose.global_position.x - 4.0, 198.0)
	await _druck("hochziehen")
	await _bilder(6)
	pruefe(dose.getragen(), "die Dose am Schrott geht nicht aufzuheben")
	await _gehe(hauptperson, 998.0)
	await _druck("hochziehen")
	await _bilder(90)
	pruefe(kasten.durch and strom.tot, "die Dose trifft den Kasten nicht, sie liegt bei %s" % dose.global_position)
	await _stelle(hauptperson, mitte, 202.0)
	await _bilder(400)
	pruefe(hauptperson.zustand == Hauptperson.FREI and absf(hauptperson.global_position.x - mitte) < 3.0, "das Kabel ist nicht tot")
	await _zu(gebiet)


## Der Bus nimmt ihn mit, und wer davor steht, wird nicht überfahren.
func _bus() -> void:
	for davor in [false, true]:
		var gebiet := await _oeffne("verfall", 0.6)
		var hauptperson := gebiet.hauptperson
		var bus: Rollt = gebiet.get_node("Welt/Bus")
		var start := bus.global_position.x
		await _stelle(hauptperson, start, 66.0)
		for i in 400:
			await get_tree().physics_frame
			if bus.unterwegs:
				break
		pruefe(bus.unterwegs, "der Bus rollt nicht los")
		if davor:
			await _stelle(hauptperson, start + 120.0, 123.0)
			await _bilder(500)
			pruefe(not bus.angekommen and hauptperson.global_position.y > 118.0 and hauptperson.global_position.x > start + 90.0, "der Bus überfährt ihn: %s" % hauptperson.global_position)
			await _hinauf(hauptperson, start + 290.0)
			await _bilder(400)
			pruefe(hauptperson.global_position.x > start + 285.0, "vor dem Bus sitzt er fest")
		else:
			for i in 500:
				await get_tree().physics_frame
				if bus.angekommen:
					break
			pruefe(hauptperson.global_position.y < 70.0 and absf(hauptperson.global_position.x - bus.global_position.x) < 30.0, "er fährt nicht mit")
			await _gehe(hauptperson, start + 300.0)
			await _hinauf(hauptperson, start + 300.0)
			pruefe(hauptperson.global_position.x > start + 295.0, "vom Bus kommt er nicht weiter")
		pruefe(bus.angekommen, "der Bus kommt nicht am Klotz an")
		await _zu(gebiet)


## Wer sich rechtzeitig versteckt, wird nicht gefunden. Krach lockt ihn weg. Erwischt er die Hauptperson, haut er danach ab.
func _lauern() -> void:
	for art: String in ["tuer", "ducken", "krach", "stehen"]:
		for saat in 8:
			seed(_grundsaat + 100 + saat)
			var gebiet := await _oeffne("haeuser", 0.2)
			var hauptperson := gebiet.hauptperson
			await _stelle(hauptperson, 1100.0, 202.0)
			await _bilder(5)
			var er := get_tree().get_first_node_in_group("verrueckter") as Verrueckter
			pruefe(er != null, "er lauert nirgends")
			if er == null:
				await _zu(gebiet)
				continue
			var getroffen := [0]
			hauptperson.aufgestanden.connect(func() -> void: getroffen[0] += 1)
			match art:
				"tuer", "stehen":
					# Er steht vor der dunklen Tür, bis er bemerkt wird.
					er.global_position.x = 1450.0
					er.revier = Vector2(1440.0, 1460.0)
					await _stelle(hauptperson, 1358.0, 202.0)
					for i in 1500:
						await get_tree().physics_frame
						if er.hat_ihn_bemerkt():
							break
					pruefe(er.hat_ihn_bemerkt(), "er bemerkt ihn nie")
					if art == "tuer":
						await _bilder(75)
						await _druck("hochziehen")
						await _bilder(4)
						pruefe(hauptperson.zustand == Hauptperson.VERSTECKT, "er tritt nicht in die Tür")
						await _bilder(600)
						pruefe(getroffen[0] == 0, "in der Tür wird er gefunden")
						await _druck("rechts")
						await _bilder(20)
						pruefe(hauptperson.zustand == Hauptperson.FREI, "er kommt nicht wieder aus der Tür")
					else:
						await _bilder(700)
						pruefe(getroffen[0] == 1, "wer stehen bleibt, wird %d Mal umgestoßen" % getroffen[0])
						await _bilder(300)
						pruefe(not is_instance_valid(er), "danach haut er nicht ab")
				"ducken":
					er.global_position.x = 1330.0
					er.revier = Vector2(1320.0, 1340.0)
					await _stelle(hauptperson, 1140.0, 202.0)
					Input.action_press("ducken")
					await _bilder(900)
					pruefe(getroffen[0] == 0 and (not is_instance_valid(er) or not er.hat_ihn_bemerkt()), "hinter dem Wrack wird er gefunden")
				"krach":
					var x := er.global_position.x
					er.hoeren(x + 160.0, 300.0)
					await _bilder(170)
					pruefe(is_instance_valid(er) and er.global_position.x > x + 90.0, "der Krach lockt ihn nicht weg")
			await _zu(gebiet)
	seed(1)


## Durch den Keller: unter dem Dampf hindurch, die Kiste unter die Leiter, hinauf.
func _keller() -> void:
	var gebiet := await _oeffne("haeuser", 0.45)
	var hauptperson := gebiet.hauptperson
	var dampf: Takt = gebiet.get_node("Welt/Dampf")
	var kiste: Schiebbar = gebiet.get_node("Welt/Kellerkiste")
	var leiter: Leiter = gebiet.get_node("Welt/Kellerleiter")
	await _stelle(hauptperson, dampf.global_position.x, 290.0)
	var getroffen := false
	for i in 420:
		await get_tree().physics_frame
		getroffen = getroffen or hauptperson.zustand == Hauptperson.GESTOSSEN
	pruefe(getroffen, "der Dampf tut ihm nichts")
	await _bilder(150)
	await _stelle(hauptperson, dampf.global_position.x - 40.0, 290.0)
	Input.action_press("ducken")
	Input.action_press("rechts")
	var heil := true
	for i in 420:
		await get_tree().physics_frame
		heil = heil and hauptperson.zustand == Hauptperson.FREI
	Input.action_release("ducken")
	Input.action_release("rechts")
	pruefe(heil and hauptperson.global_position.x > dampf.global_position.x + 30.0, "geduckt kommt er nicht unter dem Dampf durch")
	# Ohne Kiste ist die Leiter zu hoch.
	await _stelle(hauptperson, leiter.global_position.x, 290.0)
	Input.action_press("hochziehen")
	for i in 5:
		await _halte("springen", 25)
		await _bilder(25)
	Input.action_release("hochziehen")
	pruefe(hauptperson.global_position.y > 280.0 and hauptperson.zustand == Hauptperson.FREI, "er erreicht die Leiter ohne Kiste: %s" % hauptperson.global_position)
	# Auch von der falschen Seite geschoben bleibt sie in ihren Grenzen, und er kommt an ihr vorbei.
	await _stelle(hauptperson, kiste.global_position.x + 60.0, 290.0)
	await _halte("links", 420)
	pruefe(is_equal_approx(kiste.global_position.x, kiste.von), "die Kiste steht links falsch")
	await _hinauf(hauptperson, kiste.von - 30.0)
	pruefe(hauptperson.global_position.x < kiste.von - 25.0, "er kommt nicht über die Kiste")
	Input.action_press("rechts")
	for i in 1500:
		await get_tree().physics_frame
		if is_equal_approx(kiste.global_position.x, kiste.bis):
			break
	Input.action_release("rechts")
	pruefe(is_equal_approx(kiste.global_position.x, kiste.bis), "die Kiste kommt nicht bis zur Leiter")
	await _hinauf(hauptperson, kiste.bis - 4.0)
	await _hin(hauptperson, leiter.global_position.x)
	Input.action_press("hochziehen")
	for i in 4:
		if hauptperson.zustand != Hauptperson.FREI or hauptperson.global_position.y < 210.0:
			break
		await _halte("springen", 25)
		await _bilder(25)
	await _bilder(150)
	Input.action_release("hochziehen")
	pruefe(hauptperson.global_position.y < 204.0 and hauptperson.zustand == Hauptperson.FREI, "mit Kiste kommt er nicht hinauf: %s" % hauptperson.global_position)
	await _zu(gebiet)


## Die Bretter brechen, wenn er stehen bleibt. Unten steht eine Leiter, und die geht auch hinunter.
func _steg() -> void:
	var gebiet := await _oeffne("haeuser", 0.0)
	var hauptperson := gebiet.hauptperson
	var brett: Bruch = gebiet.get_node("Welt/Brett2")
	var leiter: Leiter = gebiet.get_node("Welt/Stegleiter")
	await _stelle(hauptperson, brett.global_position.x, 200.0)
	await _bilder(60)
	pruefe(not brett.gebrochen, "das Brett bricht zu früh")
	await _bilder(200)
	pruefe(brett.gebrochen and hauptperson.global_position.y > 275.0, "das Brett bricht nicht")
	await _gehe(hauptperson, leiter.global_position.x)
	await _hin(hauptperson, leiter.global_position.x)
	await _halte("hochziehen", 34)
	pruefe(hauptperson.zustand == Hauptperson.KLETTERT and hauptperson.global_position.y < 262.0, "er klettert nicht")
	var hier := hauptperson.global_position.y
	await _bilder(30)
	pruefe(hauptperson.global_position.y == hier, "auf der Leiter rutscht er")
	await _halte("ducken", 90)
	pruefe(hauptperson.zustand == Hauptperson.FREI and hauptperson.global_position.y > 278.0, "er kommt nicht wieder hinunter")
	await _halte("hochziehen", 200)
	pruefe(hauptperson.zustand == Hauptperson.FREI and hauptperson.global_position.y < 202.0 and hauptperson.global_position.x > 4992.0, "er kommt nicht hinauf: %s" % hauptperson.global_position)
	# Von oben steigt er mit Ducken auf die Leiter, und springen lässt ihn los.
	await _hin(hauptperson, 5000.0)
	await _druck("ducken")
	await _bilder(6)
	pruefe(hauptperson.zustand == Hauptperson.KLETTERT, "von oben kommt er nicht auf die Leiter")
	await _druck("springen")
	await _bilder(60)
	pruefe(hauptperson.zustand == Hauptperson.FREI and hauptperson.global_position.y > 275.0, "er springt nicht von der Leiter")
	await _zu(gebiet)


## Die Last trägt ihn hinüber. Fällt er, kommt er über die Leiter zurück.
func _last() -> void:
	var gebiet := await _oeffne("neubau")
	var hauptperson := gebiet.hauptperson
	var last: Pendel = gebiet.get_node("Welt/Last")
	var wo := last.von_bis()
	await _stelle(hauptperson, last.global_position.x, 199.0)
	var leiter: Leiter = gebiet.get_node("Welt/Gerueststiege")
	await _gehe(hauptperson, leiter.global_position.x + 4.0)
	await _hin(hauptperson, leiter.global_position.x)
	await _halte("hochziehen", 230)
	pruefe(hauptperson.global_position.y < 74.0 and hauptperson.global_position.x < 2000.0, "aus der Lücke kommt er nicht zurück aufs Dach: %s" % hauptperson.global_position)
	# Mitten auf der Last bleibt er stehen und wird mitgenommen.
	hauptperson.global_position = last.mitte() + Vector2(0, -1)
	hauptperson.velocity = Vector2.ZERO
	var weit := Vector2(INF, -INF)
	for i in 500:
		await get_tree().physics_frame
		weit = Vector2(minf(weit.x, hauptperson.global_position.x), maxf(weit.y, hauptperson.global_position.x))
	pruefe(hauptperson.global_position.distance_to(last.mitte()) < 8.0, "er rutscht von der Last: %s" % (hauptperson.global_position - last.mitte()))
	pruefe(weit.y - weit.x > 110.0, "die Last nimmt ihn nur %.0f weit mit" % (weit.y - weit.x))
	for i in 900:
		await get_tree().physics_frame
		if last.mitte().x > last.global_position.x + 57.0:
			break
	await _gehe(hauptperson, wo.y + 20.0)
	pruefe(hauptperson.global_position.y < 74.0 and hauptperson.global_position.x > wo.y, "von der Last kommt er nicht aufs zweite Dach: %s" % hauptperson.global_position)
	await _zu(gebiet)


## Am Faden folgt er 4 Bilder später als danach. Dreht er um, wird der Faden locker.
func _am_faden() -> void:
	var dauer: Array[int] = []
	for frei: bool in [false, true]:
		var gebiet := await _oeffne("wald" if not frei else "verfall")
		var hauptperson := gebiet.hauptperson
		await _stelle(hauptperson, 420.0, 200.0)
		await _bilder(30)
		var start := hauptperson.global_position.x
		Input.action_press("rechts")
		for i in 40:
			await get_tree().physics_frame
			if absf(hauptperson.global_position.x - start) > 0.05:
				dauer.append(i)
				break
		Input.action_release("rechts")
		if not frei:
			await _stelle(hauptperson, 2700.0, 198.0)
			await _halte("rechts", 90)
			var straff := hauptperson.faden.spannung
			await _halte("links", 110)
			var locker := hauptperson.faden.spannung
			pruefe(straff > 0.3 and locker < straff * 0.4, "der Faden lässt nicht locker: %.2f, dann %.2f" % [straff, locker])
		await _zu(gebiet)
	pruefe(dauer.size() == 2 and dauer[0] - dauer[1] == 4, "die Verspätung stimmt nicht: %s Bilder" % [dauer])


## Was er in der ersten Straße tut, ist in den nächsten schon passiert. Das Spiegelbild bleibt am Ende stehen.
func _strasse() -> void:
	var gebiet := await _oeffne("haeuser")
	var hauptperson := gebiet.hauptperson
	var schleife: Schleife = gebiet.get_node("Welt/Schleife")
	var dose: Wurfding = gebiet.get_node("Welt/Dose5")
	var anfang := schleife.global_position.x
	var lang := schleife.laenge
	pruefe(lang > 480.0, "zwei gleiche Stellen sind zugleich zu sehen")
	# Der Nebel verdeckt die Häuser dahinter nur hier, und ihre Farbe behalten sie.
	for n: String in ["Fern", "Mitte"]:
		var schicht: CanvasItem = gebiet.get_node("Hintergrund/" + n)
		pruefe(schicht.modulate.a == 1.0 and schicht.modulate.get_luminance() < 0.8, n + " hat die falsche Farbe: %s" % schicht.modulate)
		await _stelle(hauptperson, anfang + lang + 200.0, 200.0)
		pruefe(schicht.modulate.a < 0.01, n + " ist hinter dem Nebel zu sehen")
		await _stelle(hauptperson, 80.0, 200.0)
	# Alles steht dreimal an derselben Stelle.
	for n: String in ["Haus1", "Haus2", "Zaun", "Laterne"]:
		var eins: Node2D = gebiet.get_node("Welt/Gleich1" + n)
		for k in [1, 2]:
			var da: Node2D = gebiet.get_node("Welt/Gleich%d%s" % [k + 1, n])
			pruefe(da.position == eins.position + Vector2(lang * k, 0), n + " steht nicht an derselben Stelle")
	await _stelle(hauptperson, dose.global_position.x, 200.0)
	await _druck("hochziehen")
	await _bilder(4)
	pruefe(dose.getragen(), "die Dose lässt sich nicht aufheben")
	await _halte("links", 8)
	await _druck("hochziehen")
	await _bilder(200)
	var wo := dose.global_position.x - anfang
	pruefe(schleife.raum(wo) == 0, "die Dose liegt woanders: %.0f" % wo)
	await _stelle(hauptperson, anfang + lang + 300.0, 200.0)
	await _bilder(5)
	pruefe(is_equal_approx(dose.global_position.x - anfang, wo + lang), "in der zweiten Straße liegt die Dose falsch")
	await _stelle(hauptperson, dose.global_position.x, 200.0)
	await _druck("hochziehen")
	await _bilder(4)
	pruefe(dose.getragen(), "in der zweiten Straße lässt sie sich nicht aufheben")
	await _stelle(hauptperson, anfang + 2.0 * lang + 250.0, 200.0)
	await _druck("hochziehen")
	await _bilder(200)
	pruefe(schleife.raum(dose.global_position.x - anfang) == 2, "mitgenommen bleibt sie nicht bei ihm")
	# Der Käfig: In der zweiten Straße sitzt der Vogel noch drin, in der dritten nicht mehr.
	await _stelle(hauptperson, anfang + schleife.kaefig.x + 11.0, 200.0)
	await _druck("hochziehen")
	await _bilder(10)
	pruefe(schleife.offen_seit == 0 and Spielstand.vogel_frei, "der Käfig geht nicht auf")
	pruefe(schleife.vogel_da(0) and schleife.vogel_da(1) and not schleife.vogel_da(2), "der Vogel ist zur falschen Zeit weg")
	# Der Spiegel
	for k in [1, 2, 3]:
		var spiegel: Spiegel = gebiet.get_node("Welt/Spiegel%d" % k)
		await _stelle(hauptperson, spiegel.global_position.x - 60.0, 200.0)
		await _gehe(hauptperson, spiegel.global_position.x + 60.0)
		pruefe(spiegel.steht == (k == 3), "Spiegel %d macht das Falsche" % k)
		if k == 3:
			# Er kam von links. So bleibt es stehen, auch wenn er zurückkommt und stehen bleibt.
			await _bilder(120)
			await _gehe(hauptperson, spiegel.global_position.x - 60.0)
			await _bilder(120)
			pruefe(spiegel.steht and not spiegel.blickt_links, "das Spiegelbild schaut ihm nach")
	await _zu(gebiet)


## Wer drückt, hält die Tür zu. Lässt er sie los, geht sie auf. Zurück durch die Straße kommt er auch.
func _tuer() -> void:
	var gebiet := await _oeffne("haeuser")
	var hauptperson := gebiet.hauptperson
	var tuer: Tuer = gebiet.get_node("Welt/Tuer")
	var x := tuer.global_position.x
	await _stelle(hauptperson, x - 90.0, 200.0)
	Input.action_press("rechts")
	await _bilder(900)
	pruefe(not tuer.auf and hauptperson.global_position.x < x, "sie geht auf, obwohl er drückt")
	pruefe(tuer.weit < 0.05, "sie ist nicht zu")
	for i in 6:
		await _halte("springen", 20)
		await _bilder(30)
	pruefe(hauptperson.global_position.x < x and hauptperson.zustand == Hauptperson.FREI, "er kommt über die Tür: %s" % hauptperson.global_position)
	Input.action_release("rechts")
	await _bilder(130)
	pruefe(tuer.auf, "sie geht nicht auf")
	await _gehe(hauptperson, x + 60.0)
	pruefe(hauptperson.global_position.x > x + 50.0, "er kommt nicht hindurch")
	await _gehe(hauptperson, x - 200.0)
	pruefe(hauptperson.global_position.x < x - 190.0, "er kommt nicht zurück")
	await _zu(gebiet)


## Im neuen Viertel sitzt der Vogel nur, wenn die Hauptperson ihm aufgemacht hat. Kommt sie näher, fliegt er auf die Laterne.
func _vogel() -> void:
	for frei: bool in [false, true]:
		Spielstand.neu_beginnen()
		Spielstand.frei = true
		Spielstand.vogel_frei = frei
		var gebiet: Gebiet = (load("res://gebiete/neubau.tscn") as PackedScene).instantiate()
		add_child(gebiet)
		await _bilder(60)
		var vogel := gebiet.get_node_or_null("Welt/Vogel") as Node2D
		pruefe((vogel != null) == frei, "der Vogel ist zur falschen Zeit am Brunnen")
		if vogel != null:
			var heim := vogel.position
			await _stelle(gebiet.hauptperson, vogel.global_position.x - 20.0, 200.0)
			await _bilder(150)
			pruefe(vogel.position.distance_to(heim) > 80.0, "er fliegt nicht weg")
			await _bilder(200)
			pruefe(vogel.position.y < 100.0, "er bleibt nicht oben sitzen")
		await _zu(gebiet)


## Bekommt er etwas selbst hin, heilt das Bein ein Stück. Jedes zählt nur einmal.
func _bewirken() -> void:
	var gebiet := await _oeffne("haeuser", 0.9)
	var hauptperson := gebiet.hauptperson
	var tuer: Tuer = gebiet.get_node("Welt/Tuer")
	await _stelle(hauptperson, tuer.global_position.x - 24.0, 200.0)
	var vorher: float = Spielstand.verletzung
	await _bilder(180)
	var nachher: float = Spielstand.verletzung
	pruefe(tuer.auf and vorher - nachher > 0.05 and vorher - nachher < 0.08, "die Tür hilft dem Bein nicht: %.3f" % (vorher - nachher))
	var leiter: Leiter = gebiet.get_node("Welt/Stegleiter")
	for i in 2:
		await _stelle(hauptperson, leiter.global_position.x, 278.0)
		vorher = Spielstand.verletzung
		await _halte("hochziehen", 220)
		var weg: float = vorher - Spielstand.verletzung
		pruefe((weg > 0.05) == (i == 0), "beim %d. Mal hilft die Leiter um %.3f" % [i + 1, weg])
	await _zu(gebiet)


## Wo der Verrückte gerade überall ist: am Fenster, hinter den Häusern oder vorn auf der Straße.
func _verrueckte(gebiet: Gebiet) -> Array[String]:
	var wo: Array[String] = []
	for n in gebiet.get_node("Welt").get_children():
		if n.is_queued_for_deletion():
			continue
		if n is ColorRect and n.z_index == -5:
			wo.append("fenster")
		elif n is Koerper and n.blattname == "verrueckter":
			wo.append("hinten")
	for n in get_tree().get_nodes_in_group("verrueckter"):
		if not n.is_queued_for_deletion():
			wo.append("vorn")
	return wo


## Erst steht er anderthalb Sekunden am Fenster, dann läuft er hinter den Häusern, dann lauert er. Nie zwei auf einmal.
func _fenster() -> void:
	for verletzung: float in [0.0, 0.4, 1.0]:
		var gebiet := await _oeffne("haeuser", verletzung)
		var hauptperson := gebiet.hauptperson
		await _stelle(hauptperson, 560.0, 202.0)
		var folge: Array[String] = []
		var hell := 0
		Input.action_press("rechts")
		for i in 2400:
			await get_tree().physics_frame
			var wo := _verrueckte(gebiet)
			pruefe(wo.size() <= 1, "es gibt ihn doppelt: %s bei x=%.0f" % [wo, hauptperson.global_position.x])
			if wo.is_empty():
				continue
			var mitte := gebiet.kamera.global_position.x
			if folge.is_empty() or folge[-1] != wo[0]:
				folge.append(wo[0])
				if wo[0] == "vorn":
					var er := get_tree().get_first_node_in_group("verrueckter") as Verrueckter
					pruefe(er.global_position.x > mitte + 245.0, "er taucht mitten im Bild auf")
					break
			if wo[0] == "fenster":
				hell += 1
				pruefe(absf(931.0 - mitte) < 234.0, "das Fenster ist nicht im Bild")
		Input.action_release("rechts")
		pruefe(folge == (["fenster", "hinten", "vorn"] as Array[String]), "die Reihenfolge stimmt nicht: %s" % [folge])
		pruefe(hell >= 88 and hell <= 92, "das Fenster ist %d Bilder lang hell" % hell)
		await _zu(gebiet)


## In der Stadt kommt die Katze einmal von hinten und geht zu ihm, egal ob er steht oder geht. Danach nie wieder.
func _katze() -> void:
	for fall: String in ["steht", "rechts", "links"]:
		var gebiet := await _oeffne("stadt")
		var hauptperson := gebiet.hauptperson
		var besuch: Katzenbesuch = gebiet.get_node("Katzenbesuch")
		var tiere := gebiet.get_node("Figuren").find_children("*", "Katze", true, false).size()
		pruefe(tiere == 0, "die Katze ist schon vor dem Gespräch da")
		for npc in gebiet.get_node("Figuren").find_children("*", "Npc", true, false):
			(npc as Npc).gesprochen = true
		await _stelle(hauptperson, {"steht": 1130.0, "rechts": 300.0, "links": 1900.0}[fall], 200.0)
		await _halte("rechts", 30)
		besuch.beginnen()
		if fall != "steht":
			Input.action_press(fall)
		var katze: Katze = null
		var nah := 9999.0
		var blick := 0.0
		for i in 1300:
			await get_tree().physics_frame
			var da := gebiet.get_node("Figuren").find_children("*", "Katze", true, false)
			if da.is_empty():
				continue
			if katze == null:
				katze = da[0]
				blick = hauptperson.blick
				var bild := gebiet.kamera.global_position.x
				pruefe(absf(katze.global_position.x - bild) > 245.0, "sie erscheint mitten im Bild")
				pruefe((katze.global_position.x - hauptperson.global_position.x) * blick < 0.0, "sie kommt nicht von hinten")
				pruefe(katze.find_children("*", "Faden", true, false).is_empty(), "die Katze hat einen Faden")
			nah = minf(nah, absf(katze.global_position.x - hauptperson.global_position.x))
			if besuch.sitzt():
				break
		pruefe(katze != null and nah < 14.0, "%s: die Katze kommt nur auf %.0f heran" % [fall, nah])
		pruefe(besuch.sitzt(), fall + ": sie setzt sich nicht")
		pruefe(Dialog.gespraech == "", "jemand sagt etwas dazu")
		Input.action_release("links")
		Input.action_release("rechts")
		if fall == "steht":
			# Bückt er sich zu ihr, kommt sie noch einmal.
			await _bilder(130)
			Input.action_press("ducken")
			await _bilder(12)
			pruefe(besuch.bei_ihm(), "er bückt sich, und sie bleibt sitzen")
			Input.action_release("ducken")
			for i in 400:
				await get_tree().physics_frame
				if besuch.sitzt():
					break
		# Sie bleibt sitzen, wenn er geht, und zeigt ihm nichts.
		if katze != null:
			var sass := katze.global_position.x
			await _bilder(60)
			pruefe(absf(katze.global_position.x - sass) < 0.5, "sie läuft vor")
		await _stelle(hauptperson, hauptperson.global_position.x + (700.0 if hauptperson.global_position.x < 1300.0 else -700.0), 200.0)
		await _bilder(200)
		pruefe(gebiet.get_node("Figuren").find_children("*", "Katze", true, false).is_empty(), fall + ": sie ist noch da")
		besuch.beginnen()
		await _bilder(300)
		pruefe(gebiet.get_node("Figuren").find_children("*", "Katze", true, false).is_empty(), fall + ": sie kommt ein zweites Mal")
		pruefe(Spielstand.katze_war_da, "der Besuch zählt nicht")
		await _zu(gebiet)


## Den Abend über schlägt keine Glocke. Fängt er von vorn an, schlägt sie einmal, und alle Fäden ziehen zugleich.
func _glocke() -> void:
	for fall: String in ["", "wieder"]:
		Spielstand.neu_beginnen()
		Spielstand.frei = true
		var gebiet: Gebiet = (load("res://gebiete/stadt.tscn") as PackedScene).instantiate()
		gebiet.einstieg = fall
		add_child(gebiet)
		var stadt: Stadt = gebiet.get_node("Ablauf")
		var schlaege := [0]
		stadt.glockenschlag.connect(func() -> void: schlaege[0] += 1)
		var leute := gebiet.get_node("Figuren").find_children("*", "Npc", true, false)
		var gezogen := 0
		for i in 3600:
			await get_tree().physics_frame
			if schlaege[0] == 1 and gezogen == 0:
				await _bilder(20)
				for n: Npc in leute:
					gezogen += 1 if n.faden.spannung > 0.6 else 0
		if fall == "wieder":
			pruefe(schlaege[0] == 1, "zu Beginn des Abends schlägt es %d-mal" % schlaege[0])
			pruefe(leute.size() > 5 and gezogen == leute.size(), "nur %d von %d Fäden ziehen mit" % [gezogen, leute.size()])
			# Auch nach dem Aufstehen bleibt es still.
			await _druck("rechts")
			await _bilder(1800)
			pruefe(gebiet.hauptperson.steuerbar, "er steht nicht auf")
			pruefe(schlaege[0] == 1, "nach dem Aufstehen schlägt es noch einmal")
		else:
			pruefe(schlaege[0] == 0, "mitten am Abend schlägt es %d-mal" % schlaege[0])
		await _zu(gebiet)


## Am nächsten Abend kommen die drei Störungen an denselben Stellen, auch wenn er sie von der anderen Seite erreicht.
func _zweiter_abend() -> void:
	Spielstand.neu_beginnen()
	Spielstand.frei = true
	var erster := {}
	var gebiet := await _abend("", erster)
	await _gehe(gebiet.hauptperson, 900.0)
	await _gehe(gebiet.hauptperson, 1750.0)
	pruefe(erster.keys() == ["fenster", "stillstand", "takt"], "am ersten Abend kommen: %s" % [erster])
	gebiet.queue_free()
	await _bilder(3)
	# Kommt er am selben Abend von der Terrasse zurück, ist alles schon gewesen, und die Fenster sind noch an.
	var nichts := {}
	gebiet = await _abend("terrasse", nichts)
	pruefe(_fenster_an(gebiet), "am selben Abend sind die Fenster wieder aus")
	await _stelle(gebiet.hauptperson, 1900.0, 200.0)
	await _gehe(gebiet.hauptperson, 1000.0)
	await _gehe(gebiet.hauptperson, 250.0)
	pruefe(nichts.is_empty(), "am selben Abend kommt noch einmal: %s" % [nichts])
	gebiet.queue_free()
	await _bilder(3)
	# Derselbe Abend von vorn. Auf der Bank und oben passiert nichts.
	for mal in 2:
		var zweiter := {}
		gebiet = await _abend("wieder", zweiter)
		pruefe(not _fenster_an(gebiet), "der Abend fängt mit hellen Fenstern an")
		await _bilder(120)
		pruefe(zweiter.is_empty(), "schon auf der Bank kommt: %s" % [zweiter])
		gebiet.queue_free()
		await _bilder(3)
		gebiet = await _abend("terrasse", zweiter)
		await _stelle(gebiet.hauptperson, 1900.0, 200.0)
		pruefe(zweiter.is_empty(), "ohne dass er vorbeikommt, kommt: %s" % [zweiter])
		for x: float in [1300.0, 700.0, 95.0, -600.0]:
			await _gehe(gebiet.hauptperson, x)
		pruefe(zweiter.size() == 3, "am nächsten Abend kommen nur: %s" % [zweiter])
		for welche: String in zweiter:
			var weit := absf(zweiter[welche] - erster[welche])
			pruefe(weit < 6.0, "%s kommt %.0f Punkte neben der alten Stelle" % [welche, weit])
		gebiet.queue_free()
		await _bilder(3)
	Spielstand.neu_beginnen()


func _abend(einstieg: String, gekommen: Dictionary) -> Gebiet:
	var gebiet: Gebiet = (load("res://gebiete/stadt.tscn") as PackedScene).instantiate()
	gebiet.einstieg = einstieg
	add_child(gebiet)
	for n: Npc in gebiet.get_node("Figuren").find_children("*", "Npc", true, false):
		n.gesprochen = true
	(gebiet.get_node("Stoerungen") as Stoerungen).passiert.connect(
		func(welche: String) -> void: gekommen[welche] = gebiet.hauptperson.global_position.x)
	await _bilder(90)
	return gebiet


func _fenster_an(gebiet: Gebiet) -> bool:
	var haeuser := gebiet.get_node("Welt").find_children("Haus*", "Sprite2D", false)
	var hell := haeuser.filter(func(h: Node) -> bool: return h.get_child_count() > 0 and (h.get_child(0) as Sprite2D).visible)
	return hell.size() == haeuser.size() - 1


## Die alte Spur kommt vom Rand und hört mitten auf der Straße auf. Läuft der Verrückte durch, hinterlässt er dieselbe.
func _spuren() -> void:
	var gebiet := await _oeffne("neubau")
	var spuren: Spuren = gebiet.get_node("Welt/Spuren")
	var alt := spuren.fremde
	pruefe(alt[0].x - spuren.flaechen[0].x < 6.0, "die alte Spur fängt erst bei %.0f an" % alt[0].x)
	for i in range(1, alt.size()):
		pruefe(absf(alt[i].x - alt[i - 1].x) <= 14.0, "bei %.0f fehlt ein Abdruck" % alt[i].x)
	var ende := alt[alt.size() - 1].x
	pruefe(ende < spuren.flaechen[0].y - 200.0, "die alte Spur hört nicht mitten auf der Straße auf")
	pruefe(spuren.vom_verrueckten and spuren.verwischt > 0 and spuren.verwischt < 15, "das Ende ist nicht verwischt")
	pruefe(spuren.seine().is_empty(), "er war noch gar nicht da")
	await _stelle(gebiet.hauptperson, 1205.0, 200.0)
	await _bilder(20)
	pruefe(get_tree().get_nodes_in_group("verrueckter").size() == 1, "der Verrückte kommt nicht")
	for i in 1500:
		await get_tree().physics_frame
		if get_tree().get_nodes_in_group("verrueckter").is_empty():
			break
	var seine := spuren.seine()
	pruefe(seine.size() > 15, "er hinterlässt nur %d Abdrücke" % seine.size())
	for i in range(1, seine.size()):
		pruefe(seine[i].y == 200.0 and absf(seine[i].x - seine[i - 1].x) >= 12.0, "seine Abdrücke liegen zu dicht")
	await _zu(gebiet)


## Nach dem Sonnenaufgang geht es weiter ins offene Land, und von dort auch wieder zurück.
func _hinueber() -> void:
	var gebiet := await _oeffne("neubau")
	var wohin: Array[String] = []
	gebiet.weiter.connect(func(ziel: String, _f: Color, _a: float, _b: float) -> void: wohin.append(ziel))
	var hauptperson := gebiet.hauptperson
	await _stelle(hauptperson, 3110.0, 199.0)
	Input.action_press("rechts")
	await _bilder(600)
	pruefe(absf(hauptperson.global_position.x - 3110.0) < 30.0, "während die Sonne aufgeht, läuft er weiter")
	await _bilder(900)
	pruefe(wohin == (["land"] as Array[String]), "nach dem Sonnenaufgang geht es nicht weiter: %s" % [wohin])
	await _zu(gebiet)
	# Aus dem Land zurück: Es ist so spät wie dort, das Licht ist an, und niemand lauert.
	gebiet = await _oeffne("land")
	await _stelle(gebiet.hauptperson, 1800.0, 198.0)
	var zeit := (gebiet.get_node("Ablauf") as Land).tageszeit()
	gebiet.queue_free()
	await _bilder(3)
	gebiet = (load("res://gebiete/neubau.tscn") as PackedScene).instantiate()
	gebiet.einstieg = "zurueck"
	add_child(gebiet)
	await _bilder(90)
	pruefe(gebiet.hauptperson.steuerbar and gebiet.hauptperson.global_position.x > 3300.0, "er kommt nicht am rechten Rand an")
	pruefe(absf((gebiet.get_node("Ablauf") as Neubau).tageszeit() - zeit) < 0.01, "im Neubau ist es %.2f statt %.2f" % [(gebiet.get_node("Ablauf") as Neubau).tageszeit(), zeit])
	await _stelle(gebiet.hauptperson, 1100.0, 199.0)
	pruefe(get_tree().get_nodes_in_group("verrueckter").is_empty(), "der Verrückte kommt ein zweites Mal")
	gebiet.queue_free()
	await _bilder(3)
	# Und wieder ins Land: Dort ist es nicht früher geworden.
	gebiet = (load("res://gebiete/land.tscn") as PackedScene).instantiate()
	add_child(gebiet)
	await _bilder(90)
	pruefe(absf((gebiet.get_node("Ablauf") as Land).tageszeit() - zeit) < 0.01, "im Land fängt der Tag von vorn an")
	await _zu(gebiet)


## Lerchen, Hasen und der Bach. Und nirgends ein Mensch oder ein Faden.
func _wiese() -> void:
	var gebiet := await _oeffne("land")
	var hauptperson := gebiet.hauptperson
	pruefe(gebiet.find_children("*", "Npc", true, false).is_empty() and get_tree().get_nodes_in_group("verrueckter").is_empty(), "im offenen Land ist jemand")
	pruefe(gebiet.find_children("*", "Faden", true, false).size() <= 1, "im offenen Land hängt ein fremder Faden")
	var lerche: Vogel = gebiet.get_node("Welt/Lerche1")
	var hase: Hase = gebiet.get_node("Welt/Hase1")
	pruefe(not lerche.fliegt and not hase.weggelaufen(), "die Tiere fliehen, bevor er da ist")
	await _stelle(hauptperson, 215.0, 199.0)
	pruefe(lerche.fliegt, "die Lerche fliegt nicht auf")
	await _stelle(hauptperson, 480.0, 199.0)
	pruefe(hase.weggelaufen(), "der Hase bleibt sitzen")
	# Durch den Bach kommt er zu Fuß, nur langsamer.
	var bach: Wasser = gebiet.get_node("Welt/Bach")
	await _stelle(hauptperson, 720.0, 208.0)
	await _bilder(20)
	pruefe(bach.steht_er_drin() and hauptperson.schritt_ton == "waten", "er steht nicht im Bach")
	Input.action_press("rechts")
	await _bilder(60)
	var v := hauptperson.velocity.x
	pruefe(v > 30.0 and v < 60.0, "im Wasser läuft er mit %.0f" % v)
	await _bilder(200)
	pruefe(hauptperson.global_position.x > 880.0, "er kommt nicht aus dem Bach heraus, x=%.0f" % hauptperson.global_position.x)
	pruefe(not bach.steht_er_drin() and hauptperson.gebremst == 1.0 and hauptperson.schritt_ton == "schritt_gras", "am Ufer watet er weiter")
	Input.action_release("rechts")
	# Über die Steine bleibt er trocken.
	await _stelle(hauptperson, 722.0, 190.0)
	await _bilder(20)
	pruefe(hauptperson.is_on_floor() and not bach.steht_er_drin(), "auf dem Trittstein steht er im Wasser, y=%.0f" % hauptperson.global_position.y)
	await _zu(gebiet)


## Steht er still, kommt eins. Rennt er, rennen sie mit.
func _pferde() -> void:
	var gebiet := await _oeffne("land")
	var hauptperson := gebiet.hauptperson
	var pferde := get_tree().get_nodes_in_group("pferd")
	pruefe(pferde.size() == 3, "es sind %d Pferde" % pferde.size())
	await _stelle(hauptperson, 1250.0, 199.0)
	var hat_gesenkt := func(p: Pferd) -> bool: return p.vertraut
	for i in 1200:
		await get_tree().physics_frame
		if pferde.any(hat_gesenkt):
			break
	pruefe(pferde.filter(hat_gesenkt).size() == 1, "es kommen %d Pferde" % pferde.filter(hat_gesenkt).size())
	var eins: Pferd = pferde.filter(hat_gesenkt)[0]
	pruefe(absf(eins.global_position.x - hauptperson.global_position.x) < 40.0, "es bleibt zu weit weg stehen")
	# Geht er weiter, geht es mit. Tippt er die Taste nur an, wird er nicht schnell genug zum Rennen.
	for i in 240:
		if i % 25 == 0:
			Input.action_release("rechts")
		elif i % 25 == 2:
			Input.action_press("rechts")
		await get_tree().physics_frame
	pruefe(absf(eins.global_position.x - hauptperson.global_position.x) < 90.0, "es kommt nicht mit, Abstand %.0f" % absf(eins.global_position.x - hauptperson.global_position.x))
	Input.action_release("rechts")
	await _zu(gebiet)
	gebiet = await _oeffne("land")
	hauptperson = gebiet.hauptperson
	pferde = get_tree().get_nodes_in_group("pferd")
	await _stelle(hauptperson, 1220.0, 199.0)
	Input.action_press("rechts")
	var galoppiert := {}
	for i in 420:
		await get_tree().physics_frame
		for p: Pferd in pferde:
			if p.koerper_bewegung() == "rennen":
				galoppiert[p.name] = true
	pruefe(galoppiert.size() == 3, "es rennen nur %d mit" % galoppiert.size())
	await _bilder(120)
	for p: Pferd in pferde:
		pruefe(p.koerper_bewegung() != "rennen", "%s rennt immer noch" % p.name)
		pruefe(p.global_position.x <= p.bis + 1.0, "%s ist aus der Wiese gelaufen" % p.name)
	await _zu(gebiet)


## In einer Böe kommt er aufrecht nicht voran, geduckt schon, und hinter einem Felsen ist es still. Irgendwann ist
## das Gewitter vorbei, auch wenn er nur wartet.
func _sturm() -> void:
	var gebiet := await _oeffne("land")
	var hauptperson := gebiet.hauptperson
	var ablauf: Land = gebiet.get_node("Ablauf")
	pruefe(ablauf.sturm() == 0.0 and not (gebiet.get_node("Regen/Flaeche") as ColorRect).visible, "es regnet schon am Morgen")
	await _stelle(hauptperson, 2260.0, 140.0)
	await _auf_boe(hauptperson)
	pruefe(ablauf.sturm() > 0.5 and hauptperson.gegenwind > 0.9, "es kommt keine Böe")
	var x := hauptperson.global_position.x
	Input.action_press("rechts")
	await _bilder(60)
	var aufrecht := hauptperson.global_position.x - x
	Input.action_release("rechts")
	await _bilder(300)
	await _auf_boe(hauptperson)
	x = hauptperson.global_position.x
	Input.action_press("ducken")
	Input.action_press("rechts")
	await _bilder(60)
	var geduckt := hauptperson.global_position.x - x
	Input.action_release("rechts")
	Input.action_release("ducken")
	pruefe(aufrecht < 14.0 and geduckt > 25.0, "in der Böe kommt er aufrecht %.0f und geduckt %.0f weit" % [aufrecht, geduckt])
	# Links von einem Felsen
	await _stelle(hauptperson, 2400.0, 130.0)
	var gespuert := 0.0
	for i in 700:
		await get_tree().physics_frame
		gespuert = maxf(gespuert, hauptperson.gegenwind)
	pruefe(gespuert < 0.3, "hinter dem Felsen weht es mit %.1f" % gespuert)
	for i in 5400:
		await get_tree().physics_frame
		if ablauf.sturm() == 0.0:
			break
	pruefe(ablauf.sturm() == 0.0 and not (gebiet.get_node("Regen/Flaeche") as ColorRect).visible, "das Gewitter hört nie auf")
	await _zu(gebiet)


func _auf_boe(hauptperson: Hauptperson) -> void:
	for i in 1200:
		await get_tree().physics_frame
		if hauptperson.gegenwind > 0.95:
			return


## Am See setzt er sich, wenn er will oder wenn er lange dort steht. Dann wird es Nacht und wieder Morgen.
func _see() -> void:
	var gebiet := await _oeffne("land")
	var hauptperson := gebiet.hauptperson
	var ablauf: Land = gebiet.get_node("Ablauf")
	var wohin: Array[String] = []
	gebiet.weiter.connect(func(ziel: String, _f: Color, _a: float, _b: float) -> void: wohin.append(ziel))
	var stein := (gebiet.get_node("Welt/Sitzstein") as Node2D).global_position.x
	await _stelle(hauptperson, stein - 40.0, 199.0)
	var abend := ablauf.tageszeit()
	await _bilder(180)
	pruefe(not ablauf.sitzt() and is_equal_approx(ablauf.tageszeit(), abend), "es wird Nacht, ohne dass er sitzt")
	await _stelle(hauptperson, stein - 6.0, 199.0)
	await _druck("hochziehen")
	await _bilder(180)
	pruefe(ablauf.sitzt() and absf(hauptperson.global_position.x - stein) < 1.0, "er setzt sich nicht")
	# Er kann jederzeit aufstehen, die Nacht geht trotzdem weiter.
	await _druck("links")
	await _bilder(120)
	pruefe(not ablauf.sitzt() and hauptperson.zustand == Hauptperson.FREI and hauptperson.steuerbar, "er kommt nicht mehr hoch")
	var zeit := ablauf.tageszeit()
	await _bilder(60)
	pruefe(ablauf.tageszeit() > zeit, "die Nacht bleibt stehen")
	# Bleibt er in der Nähe, setzt er sich von selbst wieder.
	await _bilder(600)
	pruefe(ablauf.sitzt(), "er setzt sich nicht von selbst")
	# Wird es wieder hell, steht er irgendwann von selbst auf und kann weiter um den See herum.
	for i in 4800:
		await get_tree().physics_frame
		if ablauf.tageszeit() > 1.77 and not ablauf.sitzt() and hauptperson.zustand == Hauptperson.FREI:
			break
	pruefe(ablauf.tageszeit() > 1.77 and not ablauf.sitzt() and wohin.is_empty(), "am Morgen sitzt er immer noch: %.2f, %s" % [ablauf.tageszeit(), wohin])
	await _bilder(600)
	pruefe(not ablauf.sitzt(), "am Morgen setzt er sich gleich wieder hin")
	Input.action_press("rechts")
	for i in 1200:
		await get_tree().physics_frame
		if not wohin.is_empty():
			break
	Input.action_release("rechts")
	pruefe(wohin == (["sumpf"] as Array[String]), "hinter dem See geht es nicht in den Sumpf: %s" % [wohin])
	await _zu(gebiet)


## Es beginnt hell, hinter seinem Haus. Zu sehen ist nur er, mit seinem Faden. Die anderen hört man höchstens.
func _aufbruch() -> void:
	var gebiet := await _oeffne("aufbruch")
	var hauptperson := gebiet.hauptperson
	pruefe(hauptperson.faden != null and hauptperson.faden.is_visible_in_tree() and hauptperson.faden.sichtbarkeit == 1.0, "sein Faden ist am Anfang nicht zu sehen")
	var leute := 0
	for n in gebiet.get_node("Figuren").get_children():
		if n is Npc:
			leute += 1
	pruefe(leute == 0, "hinter dem Haus ist jemand zu sehen")
	pruefe(gebiet.find_children("*", "Gemurmel", true, false).size() >= 2, "man hört auch niemanden")
	pruefe(gebiet.palette.vignette < 0.2 and gebiet.palette.himmel_unten.v > 0.7, "der Anfang ist zu dunkel")
	var katze := gebiet.get_node("Figuren/Katze") as Katze
	var weiter: Array[String] = []
	gebiet.weiter.connect(func(ziel: String, _f: Color, _a: float, _b: float) -> void: weiter.append(ziel))
	Input.action_press("rechts")
	for i in 3600:
		await get_tree().physics_frame
		if i % 400 == 399:
			pruefe(not is_instance_valid(katze) or katze.global_position.x > hauptperson.global_position.x - 30.0, "bei %d hat er die Katze überholt" % hauptperson.global_position.x)
		if not weiter.is_empty():
			break
	pruefe(weiter == (["wald"] as Array[String]), "aus dem Garten geht es nicht in den Wald: %s, x %d" % [weiter, hauptperson.global_position.x])
	await _zu(gebiet)


## Die Katze rennt weg und verschwindet im Nebel. Er rennt hinterher und über die Kante.
func _jagd() -> void:
	var gebiet := await _oeffne("wald")
	var hauptperson := gebiet.hauptperson
	var katze := gebiet.get_node("Figuren/Katze") as Katze
	var klippe := gebiet.get_node("Welt/Klippe") as Klippe
	katze.zurueck(3000.0)
	await _stelle(hauptperson, 3090.0, 199.0)
	var kante := klippe.global_position.x
	Input.action_press("rechts")
	var rannte := false
	var weg_bei := INF
	var stand := 0
	var laengste := 0
	var gefallen := false
	for i in 900:
		await get_tree().physics_frame
		rannte = rannte or hauptperson.rennt()
		if weg_bei == INF and (not is_instance_valid(katze) or not katze.visible):
			weg_bei = hauptperson.global_position.x
		if hauptperson.zustand == Hauptperson.FREI:
			stand = stand + 1 if hauptperson.velocity.x < 5.0 else 0
			laengste = maxi(laengste, stand)
		if hauptperson.global_position.y > 215.0:
			gefallen = true
			break
	Input.action_release("rechts")
	pruefe(weg_bei < kante - 60.0, "die Katze ist noch da, wenn er an die Kante kommt: %.0f" % weg_bei)
	pruefe(rannte, "er rennt ihr nicht nach")
	pruefe(laengste < 12, "er bleibt vor der Kante stehen, %d Bilder lang" % laengste)
	pruefe(gefallen, "er fällt nicht, er steht bei %s" % hauptperson.global_position)
	await _bilder(90)
	pruefe(hauptperson.faden != null, "der Faden reißt schon, bevor er hängt")
	await _zu(gebiet)


## Er sammelt etwas, pustet in die Glut, kocht und isst. Danach geht es dem Bein besser.
func _forst() -> void:
	var gebiet := await _oeffne("forst", 0.9)
	var hauptperson := gebiet.hauptperson
	for name: String in ["Pilze1", "Kraut1", "Beutel"]:
		var s := gebiet.get_node("Welt/" + name) as Sammelbar
		var vorher: int = Spielstand.zutaten
		await _stelle(hauptperson, s.global_position.x - 8.0, s.global_position.y)
		await _druck("hochziehen")
		await _bilder(30)
		pruefe(s.genommen and Spielstand.zutaten == vorher + 1, "%s lässt sich nicht mitnehmen" % name)
	var k := gebiet.get_node("Welt/Kochstelle") as Kochstelle
	await _stelle(hauptperson, k.global_position.x + 30.0, 200.0)
	pruefe(k.feuer == 0.0, "das Feuer brennt schon")
	await _druck("hochziehen")
	await _bilder(330)
	pruefe(k.feuer > 0.9, "das Feuer geht nicht an")
	pruefe(hauptperson.zustand == Hauptperson.FREI, "nach dem Pusten hängt er fest")
	await _druck("hochziehen")
	await _bilder(80)
	pruefe(k.sitzt() and hauptperson.koerper.animation == &"am_feuer", "er setzt sich nicht ans Feuer")
	await _druck("hochziehen")
	await _bilder(150)
	pruefe(k.drin == 3 and Spielstand.zutaten == 0, "es kommt nichts in den Topf: %d" % k.drin)
	await _bilder(560)
	pruefe(k.fertig(), "es wird nicht gar")
	# Ganz gut wird das Bein erst, wenn er einmal geschlafen hat.
	Spielstand.geschlafen = true
	var bein: float = Spielstand.verletzung
	await _druck("hochziehen")
	await _bilder(320)
	pruefe(k.gegessen == 3 and Spielstand.verletzung < bein - 0.3, "das Essen hilft nicht: %.2f, vorher %.2f" % [Spielstand.verletzung, bein])
	await _bilder(20)
	await _druck("rechts")
	pruefe(not k.sitzt() and hauptperson.zustand == Hauptperson.FREI, "er steht nicht wieder auf")
	# Unter dem Stamm am Seil kommt er auch zu Fuß durch.
	await _stelle(hauptperson, 2720.0, 236.0)
	await _gehe(hauptperson, 2860.0)
	pruefe(hauptperson.global_position.x > 2858.0 and hauptperson.global_position.y < 200.0, "aus dem Schlamm kommt er nicht heraus: %s" % hauptperson.global_position)
	await _zu(gebiet)
	pruefe(Spielstand.zutaten == 0, "die Pilze bleiben über den Neuanfang hinweg")


func _spielkatze(gebiet: Gebiet) -> Spielkatze:
	return (gebiet.get_node("Begleitung") as Begleitung).katze()


## Der zweite Spieler übernimmt die Katze, die schon da ist, und gibt sie wieder her.
func _zu_zweit() -> void:
	var gebiet := await _oeffne("wald")
	var hauptperson := gebiet.hauptperson
	var alte := gebiet.get_node("Figuren/Katze") as Katze
	pruefe(_spielkatze(gebiet) == null, "allein ist schon eine zweite Katze da")
	Eingabe.katze_an_tastatur()
	await _bilder(10)
	var katze := _spielkatze(gebiet)
	pruefe(katze != null and not alte.visible, "die Katze lässt sich nicht übernehmen")
	if katze == null:
		Eingabe.allein()
		await _zu(gebiet)
		return
	var x := katze.global_position.x
	await _halte("katze_rechts", 40)
	pruefe(katze.global_position.x > x + 30.0, "sie läuft nicht nach rechts")
	await _bilder(20)
	var boden := katze.global_position.y
	Input.action_press("katze_springen")
	var hoechster := boden
	for i in 40:
		await get_tree().physics_frame
		hoechster = minf(hoechster, katze.global_position.y)
	Input.action_release("katze_springen")
	pruefe(hoechster < boden - 30.0, "sie springt nur %.0f hoch" % (boden - hoechster))
	# Läuft er davon, kommt sie nach.
	await _stelle(hauptperson, 1100.0, 190.0)
	await _bilder(420)
	pruefe(is_instance_valid(katze) and absf(katze.global_position.x - hauptperson.global_position.x) < 260.0, "sie bleibt zurück: %s" % katze.global_position)
	# An der Klippe fällt nur er.
	var kante := (gebiet.get_node("Welt/Klippe") as Node2D).global_position.x
	await _stelle(hauptperson, 3120.0, 199.0)
	katze.global_position = Vector2(3140.0, 190.0)
	Input.action_press("katze_rechts")
	Input.action_press("rechts")
	for i in 700:
		await get_tree().physics_frame
		if hauptperson.global_position.y > 230.0:
			break
	await _bilder(60)
	pruefe(hauptperson.global_position.y > 205.0, "zu zweit fällt er nicht")
	pruefe(is_instance_valid(katze) and katze.global_position.x < kante and katze.global_position.y < 215.0, "sie fällt mit: %s" % katze.global_position)
	Input.action_release("katze_rechts")
	Eingabe.allein()
	await _zu(gebiet)


## Sie springt ihm auf die Schulter, reitet mit und springt wieder ab. Hört der zweite Spieler auf, läuft sie weg.
func _schulter() -> void:
	var gebiet := await _oeffne("forst")
	var hauptperson := gebiet.hauptperson
	Eingabe.katze_an_tastatur()
	await _bilder(200)
	var katze := _spielkatze(gebiet)
	pruefe(katze != null, "im Wald kommt keine Katze dazu")
	if katze != null:
		if katze.lage != Spielkatze.GETRAGEN:
			katze.global_position = hauptperson.global_position + Vector2(-12.0, -2.0)
			await _bilder(20)
			await _druck("katze_machen")
			await _bilder(60)
		pruefe(katze.lage == Spielkatze.GETRAGEN, "sie kommt nicht auf seine Schulter: %d" % katze.lage)
		await _gehe(hauptperson, hauptperson.global_position.x + 120.0)
		pruefe(katze.global_position.distance_to(hauptperson.global_position) < 34.0, "sie bleibt beim Tragen zurück")
		await _druck("katze_springen")
		await _bilder(60)
		pruefe(katze.lage == Spielkatze.FREI, "sie kommt nicht herunter: %d" % katze.lage)
	Eingabe.allein()
	await _bilder(420)
	pruefe(_spielkatze(gebiet) == null, "sie geht nicht wieder")
	pruefe(Input.is_action_pressed("links") == false and not Eingabe.zu_zweit(), "die Tasten bleiben geteilt")
	await _zu(gebiet)


## Zwischen zwei Rechenschritten gleitet das Bild, und nichts rastet einzeln ein.
func _weich() -> void:
	pruefe(get_tree().physics_interpolation, "die Bewegung wird nicht geglättet")
	pruefe(not get_viewport().snap_2d_transforms_to_pixel, "jedes Bild rastet für sich ein")
	var gebiet := await _oeffne("wald")
	var schritte: Array[float] = []
	Input.action_press("rechts")
	await _bilder(180)
	var vorher := gebiet.kamera.global_position.x
	for i in 60:
		await get_tree().physics_frame
		schritte.append(gebiet.kamera.global_position.x - vorher)
		vorher = gebiet.kamera.global_position.x
	Input.action_release("rechts")
	var ruck := 0.0
	for i in range(1, schritte.size()):
		ruck = maxf(ruck, absf(schritte[i] - schritte[i - 1]))
	pruefe(ruck < 0.12 and schritte.min() > 0.2, "die Kamera ruckt: %.2f von einem Bild zum nächsten" % ruck)
	await _zu(gebiet)

## Fünf Hunde, die auch ohne ihn etwas zu tun haben. Niemand verlässt das Revier, niemand kommt auf ein Dach.
func _rudel() -> void:
	seed(_grundsaat + 7)
	var gebiet := await _oeffne("verfall", 0.6)
	(gebiet.get_node("Tageslauf") as Tageslauf).steht = true
	var rudel: Rudel = gebiet.get_node("Figuren/Rudel")
	var hunde := rudel.hunde()
	pruefe(hunde.size() >= 3 and hunde.size() <= 5, "es sind %d Hunde" % hunde.size())
	var getan := {}
	for i in 60 * 150:
		await get_tree().physics_frame
		for h: Rudelhund in hunde:
			getan[h.tun] = getan.get(h.tun, 0) + 1
			var ort := h.global_position
			if ort.x < rudel.revier.x - 40.0 or ort.x > rudel.revier.y + 40.0 or ort.y < 150.0 or ort.y > 230.0:
				pruefe(false, "%s ist bei %s" % [h.name, ort])
				await _zu(gebiet)
				return
	for was: Array in [[1, "schläft"], [2, "streunt"], [3, "frisst"], [4, "streitet"]]:
		pruefe(getan.get(was[0], 0) > 60, "keiner %s" % was[1])
	pruefe(getan.get(8, 0) == 0, "sie jagen ihn, obwohl er weit weg ist")
	await _zu(gebiet)


func _allein_mit(gebiet: Gebiet, name: String, x: float) -> Rudelhund:
	(gebiet.get_node("Tageslauf") as Tageslauf).steht = true
	var rudel: Rudel = gebiet.get_node("Figuren/Rudel")
	var seiner: Rudelhund = null
	for h: Rudelhund in rudel.hunde():
		if h.name == name:
			seiner = h
			h.hunger = 0.48
			h.muede = 0.0
			h.tun = 0
			h.global_position = Vector2(x, 199.0)
		else:
			h.hunger = 0.0
			h.muede = 0.9
			h.tun = 1
			h.global_position = Vector2(3270.0, 202.0)
	return seiner


## Er knurrt erst, dann rennt er. Auf dem Dach, unter Brettern und in der Tür hat er ihn nicht. Ein Stein hält ihn auf,
## Futter lenkt ihn ab.
func _beute() -> void:
	for fall: String in ["stehen", "dach", "graben", "tuer", "stein", "futter"]:
		seed(_grundsaat + 3)
		var gebiet := await _oeffne("verfall", 0.6)
		var hauptperson := gebiet.hauptperson
		var rudel: Rudel = gebiet.get_node("Figuren/Rudel")
		var ort: Vector2 = {"dach": Vector2(1530, 119), "graben": Vector2(1760, 223), "tuer": Vector2(1521, 200)}.get(fall, Vector2(1600, 200))
		await _stelle(hauptperson, ort.x, ort.y)
		if fall == "graben":
			Input.action_press("ducken")
			await _bilder(10)
		var hund := _allein_mit(gebiet, "Schnelle" if fall != "stein" else "Junger1", ort.x + 110.0)
		var lauf: Tageslauf = gebiet.get_node("Tageslauf")
		var geknurrt := 0
		var erwischt := -1
		if fall == "tuer":
			await _druck("hochziehen")
		if fall == "futter":
			var brocken: Wurfding = gebiet.get_node("Welt/Futter2")
			brocken.global_position = Vector2(ort.x + 170.0, 196.0)
		if fall == "stein":
			(gebiet.get_node("Welt/Stein3") as Wurfding).global_position = Vector2(ort.x + 4.0, 197.0)
			await _bilder(4)
			hauptperson.blick = 1.0
			await _druck("hochziehen")
			pruefe(hauptperson.haende_voll, "er hebt den Stein nicht auf")
		var geflohen := false
		for i in 60 * 12:
			await get_tree().physics_frame
			# Trottet er in die andere Richtung davon, sagt das hier nichts. Er soll hinschauen.
			if fall in ["stehen", "stein"] and hund.tun in [0, 2]:
				hund.tun = 0
				hund.blick = -1.0
			geknurrt += 1 if hund.tun == 7 else 0
			geflohen = geflohen or hund.tun == 11
			if fall == "stein" and hauptperson.haende_voll and hund.tun in [7, 8, 10]:
				hauptperson.blick = signf(hund.global_position.x - ort.x)
				await _druck("hochziehen")
			if lauf.schlaeft:
				erwischt = i
				break
		match fall:
			"stehen":
				pruefe(erwischt > 120 and geknurrt >= 80, "er hat ihn nach %d Bildern, geknurrt hat er %d" % [erwischt, geknurrt])
			"stein":
				pruefe(geflohen, "vor dem Stein läuft er nicht weg")
			"futter":
				pruefe(erwischt < 0 and hund.hunger < 0.4, "das Futter lenkt ihn nicht ab, Hunger %.2f" % hund.hunger)
			_:
				pruefe(erwischt < 0, "%s: er hat ihn trotzdem" % fall)
		Input.action_release("ducken")
		pruefe(rudel.erwischt_zahl == (1 if erwischt >= 0 else 0), "%s: gezählt wurden %d" % [fall, rudel.erwischt_zahl])
		await _zu(gebiet)


## Nach dem Zupacken ist es ein Tag später. Was er bewegt hat, bleibt, und das Bein wird erst danach ganz gut.
func _schlafen() -> void:
	var gebiet := await _oeffne("verfall", 0.7)
	Spielstand.datei = "user://pruefung.json"
	Spielstand.vergessen()
	_traumlos()
	var hauptperson := gebiet.hauptperson
	var lauf: Tageslauf = gebiet.get_node("Tageslauf")
	var dose: Wurfding = gebiet.get_node("Welt/Dose1")
	var lampe: CanvasItem = gebiet.get_node("Welt/Licht5")
	Spielstand.verletzung = 0.6
	await _halte("rechts", 200)
	pruefe(Spielstand.verletzung >= 0.6, "das Bein heilt, ohne dass er geschlafen hat: %.2f" % Spielstand.verletzung)
	pruefe(lampe.visible, "die Tonne brennt am ersten Tag nicht")
	var wagen: Schiebbar = gebiet.get_node("Welt/Wagen")
	wagen.global_position.x = 3480.0
	await _stelle(hauptperson, 1000.0, 200.0)
	gebiet.get_node("Figuren/Rudel").emit_signal("erwischt", 1.0)
	await _bilder(40)
	pruefe(lauf.schlaeft and hauptperson.zustand == Hauptperson.GESTOSSEN, "er geht nicht zu Boden")
	await _bilder(60 * 9)
	var bett: Schlafplatz = gebiet.get_node("Welt/Bett1")
	pruefe(not lauf.schlaeft and hauptperson.zustand == Hauptperson.FREI and absf(hauptperson.global_position.x - bett.global_position.x) < 6.0, "er wacht nicht am Schlafplatz auf: %s" % hauptperson.global_position)
	pruefe(Spielstand.tag == 2 and Spielstand.geschlafen, "es ist nicht der nächste Tag")
	pruefe(absf(wagen.global_position.x - 3480.0) < 2.0, "der Wagen steht wieder am Anfang")
	pruefe(not lampe.visible and dose != null, "am nächsten Tag brennt die Tonne noch")
	Spielstand.verletzung = 0.6
	await _halte("rechts", 200)
	pruefe(Spielstand.verletzung < 0.6, "nach dem Schlafen heilt das Bein nicht")
	# Im zweiten Bett schläft er mit E, und von dort geht es nach dem Laden weiter.
	var bett2: Schlafplatz = gebiet.get_node("Welt/Bett2")
	await _stelle(hauptperson, bett2.global_position.x - 20.0, bett2.global_position.y)
	await _druck("hochziehen")
	await _bilder(60 * 13)
	pruefe(Spielstand.tag == 3 and absf(hauptperson.global_position.x - bett2.global_position.x) < 6.0, "im zweiten Bett schläft er nicht: Tag %d" % Spielstand.tag)
	gebiet.queue_free()
	await _bilder(3)
	Spielstand.neu_beginnen()
	pruefe(Spielstand.laden() and Spielstand.tag == 3 and Spielstand.schlaf_szene == "verfall", "der Stand ist nicht gespeichert")
	gebiet = (load("res://gebiete/verfall.tscn") as PackedScene).instantiate()
	add_child(gebiet)
	await _bilder(60 * 9)
	hauptperson = gebiet.hauptperson
	pruefe(absf(hauptperson.global_position.x - 3750.0) < 8.0 and hauptperson.zustand == Hauptperson.FREI, "nach dem Laden wacht er woanders auf: %s" % hauptperson.global_position)
	pruefe(absf((gebiet.get_node("Welt/Wagen") as Node2D).global_position.x - 3480.0) < 2.0, "nach dem Laden steht der Wagen am Anfang")
	Spielstand.vergessen()
	pruefe(not Spielstand.laden(), "nach dem Ende ist der Stand noch da")
	Spielstand.datei = ""
	await _zu(gebiet)


## Am Abend schlägt weit weg die Glocke, dann wird es dunkel. Mehr passiert nicht: Vom Himmel kommt nichts, die Hunde
## machen weiter, und wer draußen steht, steht am nächsten Morgen noch da.
func _nacht_draussen() -> void:
	for szene: String in ["verfall", "haeuser"]:
		seed(_grundsaat + 5)
		var gebiet := await _oeffne(szene, 0.6)
		var hauptperson := gebiet.hauptperson
		var lauf: Tageslauf = gebiet.get_node("Tageslauf")
		(gebiet.get_node("Figuren/Rudel") as Rudel).pause = true
		var jaeger := gebiet.get_node_or_null("Figuren/Jaeger") as Jaeger
		if jaeger != null:
			jaeger.pause = true
		var x := 1200.0 if szene == "verfall" else 2560.0
		await _stelle(hauptperson, x, 200.0)
		var glocken := [0]
		lauf.geschlagen.connect(func() -> void: glocken[0] += 1)
		Spielstand.uhr = 0.999
		await _bilder(60 * 90)
		pruefe(glocken[0] == 1, "%s: Die Glocke schlägt %d Mal" % [szene, glocken[0]])
		pruefe(Spielstand.uhr > 0.09 and Spielstand.uhr < 0.12, "%s: Die Zeit läuft falsch: %.3f" % [szene, Spielstand.uhr])
		pruefe(Spielstand.tag == 1 and hauptperson.zustand == Hauptperson.FREI and absf(hauptperson.global_position.x - x) < 2.0, "%s: Der Abend macht etwas mit ihm: %s" % [szene, hauptperson.global_position])
		pruefe(gebiet.find_children("*", "Faden", true, false).filter(func(f: Node) -> bool: return not hauptperson.is_ancestor_of(f)).is_empty(), "%s: Draußen hängen fremde Fäden" % szene)
		await _zu(gebiet)


## Die gespielte Katze miaut, und der Hund lässt von ihm ab. Ihr selbst passiert nichts.
func _weglocken() -> void:
	seed(_grundsaat + 9)
	var gebiet := await _oeffne("verfall", 0.6)
	Eingabe.katze_an_tastatur()
	await _bilder(30)
	(gebiet.get_node("Tageslauf") as Tageslauf).steht = true
	_allein_mit(gebiet, "Schnelle", 3100.0)
	await _stelle(gebiet.hauptperson, 1640.0, 200.0)
	await _bilder(60)
	var katze := _spielkatze(gebiet)
	for i in 600:
		await get_tree().physics_frame
		if katze.lage == Spielkatze.FREI:
			break
	var hund := _allein_mit(gebiet, "Schnelle", 1720.0)
	for i in 400:
		await get_tree().physics_frame
		katze.global_position = Vector2(1860.0, 199.0)
		if hund.tun == 7:
			break
	pruefe(hund.tun == 7, "der Hund knurrt ihn nicht an")
	await _druck("katze_machen")
	var hinter_ihr := 0
	for i in 200:
		await get_tree().physics_frame
		hinter_ihr += 1 if hund.tun == 12 else 0
	pruefe(hinter_ihr > 100 and hund.global_position.x > 1760.0, "er läuft der Katze nicht nach: %d Bilder, x %d" % [hinter_ihr, hund.global_position.x])
	pruefe(not (gebiet.get_node("Tageslauf") as Tageslauf).schlaeft, "er hat ihn trotzdem")
	Eingabe.allein()
	await _zu(gebiet)


## Mit einem gespeicherten Stand geht es am Schlafplatz weiter. Aus der Pause geht es ins Startmenü.
func _weiterspielen() -> void:
	Spielstand.neu_beginnen()
	Spielstand.datei = "user://pruefung2.json"
	Spielstand.frei = true
	Spielstand.ausgeschlafen("verfall", "Bett2")
	Spielstand.speichern()
	Spielstand.neu_beginnen()
	var haupt: Haupt = (load("res://spiel/haupt.tscn") as PackedScene).instantiate()
	add_child(haupt)
	await _bilder(60 * 4)
	pruefe(haupt.aktueller_name == "titelbild", "am Anfang steht nicht das Titelbild, sondern: " + haupt.aktueller_name)
	pruefe(_menuezeilen(haupt)[0] == "Weiter", "mit einem Stand fehlt „Weiter“ im Menü")
	await _ereignis("menue_ok")
	await _bilder(60 * 9)
	var hauptperson := get_tree().get_first_node_in_group("hauptperson") as Hauptperson
	pruefe(haupt.aktueller_name == "verfall" and absf(hauptperson.global_position.x - 3750.0) < 8.0, "es geht nicht am Schlafplatz weiter: %s, %s" % [haupt.aktueller_name, hauptperson.global_position])
	await _ereignis("pause")
	await _bilder(10)
	pruefe(get_tree().paused, "die Pause geht nicht auf")
	pruefe(not "Von vorn" in _menuezeilen(haupt), "„Von vorn“ steht noch in der Pause")
	await _waehle(haupt, "Zum Startmenü")
	await _bilder(60 * 4)
	pruefe(haupt.aktueller_name == "titelbild" and not get_tree().paused and _menuezeilen(haupt)[0] == "Weiter", "„Zum Startmenü“ führt nach %s" % haupt.aktueller_name)
	Spielstand.vergessen()
	Spielstand.datei = ""
	haupt.queue_free()
	await _bilder(3)
	Spielstand.neu_beginnen()


## Vier Spielstände. Sie kommen sich nicht in die Quere, lassen sich in der Pause ablegen, laden und löschen.
func _spielstaende() -> void:
	Spielstand.neu_beginnen()
	Spielstand.datei = "user://pruefung3.json"
	for i in range(1, 5):
		Spielstand.loeschen(i)
	# Ein Stand von früher: ohne Ort, ohne Zeit, und bei den Gesprächen steht nur, wie oft.
	var alt := FileAccess.open(Spielstand.datei, FileAccess.WRITE)
	alt.store_string(JSON.stringify({"fassung": 1, "szene": "verfall", "platz": "Bett2", "tag": 3, "uhr": 0.74, "abende": 2, "gehoert": {"satz": 2}, "welt": {"a/b": 1}}))
	alt.close()
	Spielstand.stand = 1
	pruefe(Spielstand.letzter() == 1 and Spielstand.leerer() == 2, "der alte Stand fehlt: %d, %d" % [Spielstand.letzter(), Spielstand.leerer()])
	pruefe(Spielstand.laden() and Spielstand.frei and Spielstand.wacht_auf and Spielstand.weiter_bei() == "verfall" and Spielstand.kennt("satz") == 2, "ein alter Stand lädt nicht richtig")
	# Alles, was er weiß, kommt am Anfang eines Gebiets wieder genauso heraus.
	Spielstand.neu_beginnen()
	Spielstand.stand = 2
	Spielstand.ankommen("aufbruch")
	pruefe(Spielstand.leerer() == 2, "ganz am Anfang wird schon gespeichert")
	Spielstand.welt["wald/ding"] = 7.0
	Spielstand.ankommen("wald")
	Spielstand.welt["wald/ding"] = 9.0
	Spielstand.neu_beginnen()
	pruefe(Spielstand.laden() and not Spielstand.frei and not Spielstand.wacht_auf and Spielstand.weiter_bei() == "wald" and Spielstand.welt["wald/ding"] == 7.0, "im Wald geht es falsch weiter")
	pruefe(Spielstand.letzter() == 2 and Spielstand.leerer() == 3, "der letzte Stand ist %d" % Spielstand.letzter())
	Spielstand.neu_beginnen()

	var haupt: Haupt = (load("res://spiel/haupt.tscn") as PackedScene).instantiate()
	add_child(haupt)
	await _bilder(60 * 4)
	pruefe(_menuezeilen(haupt) == PackedStringArray(["Weiter", "Neues Spiel", "Spielstände", "Zu zweit", "Steuerung", "Einstellungen", "Beenden"]), "falsches Menü: %s" % _menuezeilen(haupt))
	await _waehle(haupt, "Weiter")
	await _bilder(60 * 4)
	pruefe(haupt.aktueller_name == "wald" and Spielstand.stand == 2, "„Weiter“ führt nach %s auf Platz %d" % [haupt.aktueller_name, Spielstand.stand])
	# In der Pause: auf einen leeren Platz ablegen, dann den ersten laden.
	await _ereignis("pause")
	await _waehle(haupt, "Spielstände")
	await _bilder(3)
	var menue := haupt.get_node("Menue") as Menue
	var schrift := (load("res://ui/thema.tres") as Theme).default_font
	for feld: Label in menue.find_children("*", "Label", true, false):
		if feld.is_visible_in_tree():
			pruefe(Rect2(0, 0, 480, 270).encloses(feld.get_global_rect()), "„%s“ ragt aus dem Bild: %s" % [feld.text, feld.get_global_rect()])
			for i in feld.text.length():
				pruefe(feld.text[i] == "\n" or schrift.has_char(feld.text.unicode_at(i)), "Zeichen „%s“ fehlt in der Schrift" % feld.text[i])
	var zeilen := _menuezeilen(haupt)
	pruefe(zeilen.size() == 5 and zeilen[0].begins_with("1:  Verfallsviertel, Tag 3") and zeilen[1].begins_with("2:  Wald") and zeilen[1].ends_with("(läuft)") and zeilen[2] == "3:  leer", "falsche Spielstände: %s" % zeilen)
	await _ereignis("menue_runter")
	await _ereignis("menue_runter")
	await _ereignis("menue_ok")
	pruefe(_menuezeilen(haupt)[2].begins_with("3:  Wald") and Spielstand.stand == 2, "auf dem leeren Platz steht nichts: %s" % _menuezeilen(haupt))
	await _ereignis("menue_ok")
	pruefe(_menuezeilen(haupt) == PackedStringArray(["Hier speichern", "Laden", "Löschen", "Zurück"]), "falsche Wahl: %s" % _menuezeilen(haupt))
	var knopf := menue.get_node("Liste").get_child(0) as Label
	pruefe(absf(knopf.get_global_rect().get_center().x - 240.0) <= 1.0, "die Liste steht nicht in der Mitte: %s" % knopf.get_global_rect())
	await _waehle(haupt, "Löschen")
	pruefe(_menuezeilen(haupt)[2] == "Wirklich löschen" and Spielstand.leerer() == 4, "beim Löschen fragt keiner nach")
	await _ereignis("menue_ok")
	pruefe(_menuezeilen(haupt)[2] == "3:  leer" and Spielstand.leerer() == 3, "der Stand ist noch da: %s" % _menuezeilen(haupt))
	await _ereignis("menue_hoch")
	await _ereignis("menue_hoch")
	await _ereignis("menue_ok")
	await _waehle(haupt, "Laden")
	await _bilder(60 * 9)
	var er := get_tree().get_first_node_in_group("hauptperson") as Hauptperson
	pruefe(haupt.aktueller_name == "verfall" and Spielstand.stand == 1 and Spielstand.tag == 3 and absf(er.global_position.x - 3750.0) < 8.0, "Laden führt nach %s, %s" % [haupt.aktueller_name, er.global_position])
	# Ein neues Spiel nimmt den ersten leeren Platz und lässt die anderen in Ruhe.
	await _ereignis("pause")
	await _waehle(haupt, "Zum Startmenü")
	await _bilder(60 * 4)
	await _waehle(haupt, "Neues Spiel")
	await _bilder(60 * 4)
	pruefe(haupt.aktueller_name == "aufbruch" and Spielstand.stand == 3 and not Spielstand.frei and Spielstand.leerer() == 3, "das neue Spiel läuft auf Platz %d in %s" % [Spielstand.stand, haupt.aktueller_name])
	# Sind alle voll, fragt es, welcher weg soll. Der bleibt noch liegen, bis er im Wald ist.
	for i in [3, 4]:
		Spielstand.schreiben(i)
	await _ereignis("pause")
	await _waehle(haupt, "Zum Startmenü")
	await _bilder(60 * 4)
	await _waehle(haupt, "Neues Spiel")
	pruefe(_menuezeilen(haupt).size() == 5 and _menuezeilen(haupt)[3].begins_with("4:  Ganz am Anfang"), "bei vier vollen Plätzen steht da: %s" % _menuezeilen(haupt))
	await _ereignis("menue_ok")
	await _waehle(haupt, "Ersetzen")
	await _bilder(60 * 4)
	pruefe(haupt.aktueller_name == "aufbruch" and Spielstand.stand == 1 and Spielstand.leerer() == 0, "Ersetzen führt nach %s" % haupt.aktueller_name)
	for i in range(1, 5):
		Spielstand.loeschen(i)
	pruefe(Spielstand.letzter() == 0, "nach dem Löschen ist noch etwas da")
	Spielstand.datei = ""
	Spielstand.stand = 1
	haupt.queue_free()
	await _bilder(3)
	Spielstand.neu_beginnen()


func _menuezeilen(haupt: Haupt) -> PackedStringArray:
	return (haupt.get_node("Menue") as Menue).zeilen()


## Geht im Menü zu dieser Zeile und nimmt sie. Vorher muss die oberste gewählt sein.
func _waehle(haupt: Haupt, zeile: String) -> void:
	var wo := _menuezeilen(haupt).find(zeile)
	pruefe(wo >= 0, "„%s“ fehlt im Menü: %s" % [zeile, _menuezeilen(haupt)])
	for i in wo:
		await _ereignis("menue_runter")
	await _ereignis("menue_ok")


## Ohne Stand gibt es kein „Weiter“. Steuerung und Einstellungen gehen auf und wieder zu, und alles passt ins Bild.
func _menue() -> void:
	Spielstand.neu_beginnen()
	Spielstand.datei = ""
	var haupt: Haupt = (load("res://spiel/haupt.tscn") as PackedScene).instantiate()
	add_child(haupt)
	await _bilder(60 * 4)
	var menue := haupt.get_node("Menue") as Menue
	pruefe(haupt.aktueller_name == "titelbild" and menue.visible, "am Anfang ist kein Menü da")
	pruefe(not get_tree().paused, "am Anfang ist das Spiel angehalten")
	pruefe(_menuezeilen(haupt) == PackedStringArray(["Neues Spiel", "Zu zweit", "Steuerung", "Einstellungen", "Beenden"]), "falsches Menü: %s" % _menuezeilen(haupt))
	# Aus dem Titelbild kommt man mit Esc nicht hinaus.
	await _ereignis("pause")
	pruefe(menue.visible and not get_tree().paused, "Esc schließt das Menü am Anfang")

	await _waehle(haupt, "Steuerung")
	var felder := menue.get_node("Steuerung") as GridContainer
	pruefe(felder.visible, "die Steuerung geht nicht auf")
	await _bilder(3)
	var schrift := (load("res://ui/thema.tres") as Theme).default_font
	for feld: Label in felder.get_children():
		pruefe(Rect2(0, 0, 480, 236).encloses(feld.get_global_rect()), "„%s“ ragt aus dem Bild: %s" % [feld.text, feld.get_global_rect()])
		for i in feld.text.length():
			pruefe(schrift.has_char(feld.text.unicode_at(i)), "Zeichen „%s“ fehlt in der Schrift" % feld.text[i])
	await _ereignis("menue_ok")
	pruefe(not felder.visible, "die Steuerung geht nicht zu")

	# Man steht noch auf „Steuerung“, eins weiter kommen die Einstellungen.
	await _ereignis("menue_runter")
	await _ereignis("menue_ok")
	await _ereignis("menue_runter")
	var zeilen := _menuezeilen(haupt)
	pruefe(zeilen.size() == 4 and zeilen[1].begins_with("Lautstärke"), "falsche Einstellungen: %s" % zeilen)
	var master := AudioServer.get_bus_index("Master")
	var vorher := AudioServer.get_bus_volume_db(master)
	var stand := zeilen[1]
	await _ereignis("menue_rechts")
	pruefe(_menuezeilen(haupt)[1] != stand and AudioServer.get_bus_volume_db(master) != vorher or AudioServer.is_bus_mute(master), "die Lautstärke ändert sich nicht")
	await _ereignis("menue_links")
	pruefe(_menuezeilen(haupt)[1] == stand and AudioServer.get_bus_volume_db(master) == vorher, "die Lautstärke geht nicht zurück")
	await _ereignis("pause")
	pruefe(_menuezeilen(haupt).size() == 5, "Esc führt nicht zurück zur Liste")

	for i in 3:
		await _ereignis("menue_hoch")
	await _ereignis("menue_ok")
	await _bilder(60 * 4)
	pruefe(haupt.aktueller_name == "aufbruch" and not menue.visible, "„Neues Spiel“ führt nach: " + haupt.aktueller_name)
	await _ereignis("pause")
	pruefe(menue.visible and get_tree().paused, "Esc hält das Spiel nicht an")
	pruefe("Steuerung" in _menuezeilen(haupt), "in der Pause fehlt die Steuerung")
	await _ereignis("pause")
	pruefe(not menue.visible and not get_tree().paused, "Esc geht nicht weiter")
	haupt.queue_free()
	await _bilder(3)


## Seine Gedanken erklären nichts, passen ins Bild und kommen mit Pausen. Der erste Mensch lässt ihn stutzen.
func _gedanken() -> void:
	var schrift := (load("res://ui/thema.tres") as Theme).default_font
	var alle: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://daten/gedanken.json"))
	var texte: Array = (alle["stehen"] as Array) + (alle["sturz"] as Array)
	for ort: String in alle["orte"]:
		var zuerst := true
		for s: Dictionary in alle["orte"][ort]:
			texte.append(s["text"])
			pruefe(int(s.has("x")) + int(s.has("bei")) + int(s.has("folgt")) == 1, "%s: „%s“ braucht x, bei oder folgt" % [ort, s["text"]])
			pruefe(not (zuerst and s.has("folgt")), ort + ": der erste Gedanke folgt auf nichts")
			zuerst = false
	for t: String in texte:
		pruefe(t.length() <= 40, "zu lang gedacht: " + t)
		for wort in TABU:
			pruefe(not t.to_lower().contains(wort), "„%s“ in: %s" % [wort, t])
		for i in t.length():
			pruefe(schrift.has_char(t.unicode_at(i)), "Zeichen „%s“ fehlt in der Schrift" % t[i])

	Spielstand.neu_beginnen()
	Spielstand.frei = true
	var stadt: Gebiet = (load("res://gebiete/stadt.tscn") as PackedScene).instantiate()
	add_child(stadt)
	await _bilder(5)
	var gedanken := stadt.get_node("Gedanken") as Gedanken
	var hauptperson := stadt.hauptperson
	var gesehen: Array[String] = []
	var zuletzt := ""
	Input.action_press("rechts")
	for i in 60 * 32:
		await get_tree().physics_frame
		if hauptperson.global_position.x > 190.0:
			Input.action_release("rechts")
		if gedanken.jetzt != zuletzt:
			zuletzt = gedanken.jetzt
			if not zuletzt.is_empty():
				gesehen.append(zuletzt)
		if not zuletzt.is_empty() and Dialog.laeuft() and i % 30 == 0:
			pruefe(gedanken.modulate.a < 1.0, "er denkt mitten im Gespräch")
	Input.action_release("rechts")
	pruefe(gesehen.size() >= 3 and gesehen[0] == "was hat … da oben" and gesehen[1] == "ich hatte doch … auch" and gesehen[2] == "aber der … der nicht. oder", "beim ersten Menschen denkt er: %s" % [gesehen])
	stadt.queue_free()
	await _bilder(3)
	Spielstand.neu_beginnen()


## Der Spielkasten: In den Häusern muss man selbst spielen, in der Stadt geht es auch ohne einen.
func _kasten() -> void:
	for szene: String in ["haeuser", "stadt"]:
		var gebiet := await _oeffne(szene)
		var hauptperson := gebiet.hauptperson
		for b in get_tree().get_nodes_in_group("bewohner"):
			(b as Npc).gesprochen = true
		var kasten := get_tree().get_first_node_in_group("kasten") as Kasten
		await _stelle(hauptperson, kasten.global_position.x - 20.0, 200.0)
		await _druck("hochziehen")
		for i in 120:
			if kasten.spiel:
				break
			await get_tree().physics_frame
		pruefe(kasten.spiel != null and hauptperson.zustand == Hauptperson.GEFUEHRT, szene + ": er spielt nicht")
		var spiel := kasten.spiel
		# Niemand drückt.
		var lage := {}
		for i in 60 * 20:
			await get_tree().physics_frame
			lage[spiel.was()] = true
		if szene == "stadt":
			pruefe(spiel.lampen == 3 and spiel.muenzen > 6 and not lage.has("Liegt"), "stadt: der Blechmann kommt nicht allein zurecht")
			# Dauernd drücken bringt ihn nicht aus dem Tritt.
			for i in 60 * 6:
				await _druck("springen" if i % 40 < 20 else "ducken")
			pruefe(spiel.lampen == 3, "stadt: falsch drücken schadet ihm")
		else:
			pruefe(lage.has("Liegt"), "haeuser: der Blechmann läuft ohne einen weiter")
			for i in 60 * 130:
				var bald: Vector2 = spiel.gleich()
				_taste("springen", (bald.x == 0.0 and bald.y < 0.1) or (spiel.was() == "Liegt" and i % 20 < 5))
				_taste("ducken", bald.x == 1.0 and bald.y < 0.15)
				await get_tree().physics_frame
				if spiel.was() == "Schaut":
					break
			_taste("springen", false)
			_taste("ducken", false)
			pruefe(spiel.was() == "Schaut" and spiel.muenzen > 20, "haeuser: der Kasten ist nicht zu schaffen: %s in Runde %d" % [spiel.was(), spiel.runde])
			await _bilder(5)
			pruefe(kasten.has_node("Blechmann"), "haeuser: unten fällt nichts heraus")
		await _halte("links", 40)
		await _bilder(5)
		pruefe(kasten.spiel == null and hauptperson.zustand == Hauptperson.FREI, szene + ": er kommt nicht mehr weg")
		await _zu(gebiet)


func _taste(aktion: String, an: bool) -> void:
	if an != Input.is_action_pressed(aktion):
		if an:
			Input.action_press(aktion)
		else:
			Input.action_release(aktion)


## Man kann den Leuten nehmen, was sie in der Hand haben, und es vertauschen. Sie machen einfach weiter.
func _haende() -> void:
	var gebiet := await _oeffne("stadt")
	var hauptperson := gebiet.hauptperson
	for b in get_tree().get_nodes_in_group("bewohner"):
		(b as Npc).gesprochen = true
	var kehrer: Npc = gebiet.get_node("Figuren/Kehrer")
	var haendler: Npc = gebiet.get_node("Figuren/Haendler")
	await _stelle(hauptperson, kehrer.global_position.x - 11.0, 200.0)
	await _druck("hochziehen")
	await _bilder(20)
	pruefe(kehrer.leer and hauptperson.haende_voll and kehrer.koerper.blattname == "kehrer_leer", "der Besen lässt sich nicht nehmen")
	var fegt := 0
	for i in 60 * 16:
		await get_tree().physics_frame
		fegt += int(kehrer.koerper.animation == &"fegen")
	pruefe(fegt > 60 * 6, "ohne Besen fegt er nicht weiter")
	# Vor den Füßen des Händlers abgelegt, der noch seine Kiste hat: Er lässt ihn liegen.
	await _stelle(hauptperson, haendler.global_position.x - 11.0, 200.0)
	Input.action_press("ducken")
	await _bilder(10)
	await _druck("hochziehen")
	await _bilder(10)
	Input.action_release("ducken")
	await _bilder(120)
	pruefe(not haendler.leer and not hauptperson.haende_voll, "der Händler nimmt den Besen, obwohl er die Kiste hat")
	var besen: Wurfding
	for w in get_tree().get_nodes_in_group("wurfding"):
		if absf((w as Wurfding).global_position.x - haendler.global_position.x) < 30.0:
			besen = w
	pruefe(besen != null and besen.liegt(), "der Besen liegt nicht beim Händler")
	# Jetzt die Kiste nehmen und sie dem Kehrer reichen.
	besen.global_position.x = haendler.global_position.x + 13.0
	await _stelle(hauptperson, haendler.global_position.x - 11.0, 200.0)
	await _druck("hochziehen")
	await _bilder(150)
	pruefe(haendler.leer and besen.global_position.y < 193.0, "der Händler nimmt nicht den Besen: %s" % besen.global_position)
	await _stelle(hauptperson, kehrer.global_position.x - 11.0, 200.0)
	await _druck("hochziehen")
	await _bilder(30)
	pruefe(not hauptperson.haende_voll and kehrer.leer, "der Kehrer nimmt die Kiste nicht")
	await _druck("hochziehen")
	await _bilder(30)
	pruefe(hauptperson.haende_voll, "die Kiste ist nicht wieder zu nehmen")
	await _stelle(hauptperson, 480.0, 200.0)
	await _druck("hochziehen")
	await _bilder(90)
	await _stelle(hauptperson, haendler.global_position.x - 11.0, 200.0)
	await _druck("hochziehen")
	await _bilder(20)
	pruefe(hauptperson.haende_voll, "der Besen ist nicht wieder zu nehmen")
	await _zu(gebiet)

	gebiet = await _oeffne("stadt")
	hauptperson = gebiet.hauptperson
	for b in get_tree().get_nodes_in_group("bewohner"):
		(b as Npc).gesprochen = true
	kehrer = gebiet.get_node("Figuren/Kehrer")
	await _stelle(hauptperson, kehrer.global_position.x - 11.0, 200.0)
	await _druck("hochziehen")
	await _bilder(40)
	await _druck("hochziehen")
	await _bilder(40)
	pruefe(not kehrer.leer and not hauptperson.haende_voll and kehrer.koerper.blattname == "kehrer", "mit seinem Besen ist nicht alles wie vorher")
	# Wer im Weg steht, wird nicht bemerkt.
	var frau: Npc = gebiet.get_node("Figuren/FrauKorb")
	frau.global_position.x = -500.0
	await _stelle(hauptperson, -470.0, 200.0)
	hauptperson.blick = -1.0
	var tritt := 0
	var vorbei := false
	for i in 60 * 40:
		var x := frau.global_position.x
		await get_tree().physics_frame
		tritt += int(is_equal_approx(x, frau.global_position.x) and frau.koerper.animation == &"laufen" and absf(x - hauptperson.global_position.x) < 14.0)
		vorbei = vorbei or (tritt > 0 and absf(x - hauptperson.global_position.x) > 40.0)
	pruefe(tritt > 150 and tritt < 1000 and vorbei, "im Weg stehen: %d Bilder auf der Stelle, vorbei %s" % [tritt, vorbei])
	await _zu(gebiet)


## Am Lager wird es Nacht. Das Feuer hält sie fern, ohne Feuer kommen sie her und tun nichts, im Sitzen wird es Morgen.
func _lager() -> void:
	var gebiet := await _oeffne("forst")
	var hauptperson := gebiet.hauptperson
	var nacht: Lagernacht = gebiet.get_node("Lagernacht")
	var feuer: Kochstelle = gebiet.get_node("Welt/Kochstelle")
	await _stelle(hauptperson, 1500.0, 206.0)
	await _bilder(60)
	pruefe(nacht.was() == "Tag" and nacht.dunkel == 0.0, "es ist schon vor dem Lager dunkel")
	await _stelle(hauptperson, 2072.0, 200.0)
	await _bilder(60 * 17)
	pruefe(nacht.was() == "Nacht" and nacht.dunkel > 0.98, "am Lager wird es nicht Nacht")
	await _druck("hochziehen")
	await _bilder(60 * 5)
	pruefe(feuer.feuer > 0.6 and feuer.holz > 10.0, "das Feuer brennt nicht")
	await _bilder(60 * 8)
	pruefe(nacht.naechster() > 80.0, "am Feuer kommen sie ihm zu nah: %.0f" % nacht.naechster())
	await _druck("springen")
	await _bilder(20)
	# Holz holen und nachlegen.
	await _stelle(hauptperson, 2168.0, 200.0)
	await _druck("hochziehen")
	await _bilder(10)
	pruefe(hauptperson.haende_voll, "er nimmt das Holz nicht")
	await _stelle(hauptperson, 2135.0, 200.0)
	var vorher := feuer.holz
	await _druck("hochziehen")
	await _bilder(10)
	pruefe(feuer.holz > vorher + 25.0 and not hauptperson.haende_voll, "das Holz kommt nicht ins Feuer")
	pruefe(get_tree().get_nodes_in_group("brennholz").size() == 5, "der Scheit ist noch da")
	# Ohne Feuer.
	feuer.holz = 0.5
	var lag := false
	var nah := 9999.0
	for i in 60 * 40:
		await get_tree().physics_frame
		lag = lag or hauptperson.zustand == Hauptperson.GESTOSSEN
		nah = minf(nah, nacht.naechster())
	pruefe(feuer.feuer == 0.0 and nah < 60.0 and nah > 20.0 and not lag, "im Dunkeln: %.0f nah, gestoßen %s" % [nah, lag])
	# Wieder anpusten, dasitzen, einnicken.
	await _stelle(hauptperson, 2072.0, 200.0)
	await _druck("hochziehen")
	await _bilder(60 * 4)
	await _druck("hochziehen")
	var kam: Array[String] = []
	for i in 60 * 45:
		await get_tree().physics_frame
		if kam.is_empty() or kam.back() != nacht.was():
			kam.append(nacht.was())
	pruefe(kam == (["Nacht", "Nickt", "Morgen"] as Array[String]) and nacht.dunkel == 0.0, "er nickt nicht ein: %s, dunkel %.2f" % [kam, nacht.dunkel])
	await _halte("rechts", 60)
	pruefe(hauptperson.zustand == Hauptperson.FREI and hauptperson.global_position.x > 2080.0, "er kommt vom Feuer nicht weg")
	await _zu(gebiet)
	# Wer nicht bleibt, kommt auch durch.
	gebiet = await _oeffne("forst")
	nacht = gebiet.get_node("Lagernacht")
	await _stelle(gebiet.hauptperson, 1900.0, 200.0)
	await _bilder(60 * 18)
	await _stelle(gebiet.hauptperson, 3400.0, 201.0)
	await _bilder(10)
	pruefe(nacht.was() == "Morgen", "hinten bleibt es Nacht")
	await _zu(gebiet)


## In die leere Wohnung kann er tragen, was er will. Es bleibt, wo er es hinstellt.
func _wohnung() -> void:
	var gebiet := await _oeffne("neubau")
	gebiet.hauptperson.steuerbar = true
	(gebiet.get_node("Ablauf") as Neubau).ueberfall = Vector2(90000, 90001)
	var hauptperson := gebiet.hauptperson
	var wohnung: Wohnung = gebiet.get_node("Welt/Wohnung")
	await _bilder(80)
	var ziele := {"Tisch": 1266.0, "Stuhl": 1246.0, "Radio": 1268.0, "Gemaelde": 1310.0, "Stehlampe": 1326.0}
	for name: String in ziele:
		var m: Moebel = gebiet.get_node("Welt/" + name)
		await _stelle(hauptperson, m.global_position.x, 201.0)
		await _druck("hochziehen")
		await _bilder(5)
		pruefe(m.getragen and hauptperson.haende_voll, name + " lässt sich nicht heben")
		await _stelle(hauptperson, ziele[name] - 7.0, 201.0)
		hauptperson.blick = 1.0
		await _druck("hochziehen")
		await _bilder(5)
		pruefe(m.drin and not m.getragen and not hauptperson.haende_voll and absf(m.global_position.x - ziele[name]) < 2.0, name + " steht nicht in der Wohnung: %s" % m.global_position)
	pruefe((gebiet.get_node("Welt/Radio") as Moebel).global_position.y < 190.0, "das Radio steht nicht auf dem Tisch")
	await _stelle(hauptperson, 1290.0, 201.0)
	await _druck("hochziehen")
	await _bilder(40)
	pruefe(wohnung.drin, "die Tür geht nicht auf")
	await _stelle(hauptperson, 1248.0, 201.0)
	await _druck("ducken")
	await _bilder(60)
	pruefe(wohnung.sitzt and hauptperson.zustand == Hauptperson.GEFUEHRT, "er setzt sich nicht: Zustand %d, steuerbar %s, Hände voll %s, drinnen %s, bei %s, Stuhl %s" % [hauptperson.zustand, hauptperson.steuerbar, hauptperson.haende_voll, wohnung.drin, hauptperson.global_position, (gebiet.get_node("Welt/Stuhl") as Node2D).global_position])
	await _druck("rechts")
	await _bilder(5)
	pruefe(not wohnung.sitzt and hauptperson.zustand == Hauptperson.FREI, "er steht nicht wieder auf")
	await _stelle(hauptperson, 1380.0, 201.0)
	await _bilder(40)
	pruefe(not wohnung.drin, "draußen bleibt das Haus offen")
	gebiet.queue_free()
	await _bilder(3)
	gebiet = (load("res://gebiete/neubau.tscn") as PackedScene).instantiate()
	add_child(gebiet)
	await _bilder(5)
	for name: String in ziele:
		pruefe(absf((gebiet.get_node("Welt/" + name) as Moebel).global_position.x - ziele[name]) < 2.0 and (gebiet.get_node("Welt/" + name) as Moebel).drin, name + " ist beim nächsten Mal wieder weg")
	await _zu(gebiet)


## Solange der Faden hält, geht er weiter, auch wenn niemand drückt. Danach steht er einfach da.
func _von_selbst() -> void:
	var gebiet := await _oeffne("aufbruch")
	Spielstand.frei = false
	var hauptperson := gebiet.hauptperson
	var gedanken: Gedanken = gebiet.get_node("Gedanken")
	await _halte("rechts", 2)
	await _stelle(hauptperson, 480.0, 200.0)
	await _bilder(60 * 3)
	pruefe(absf(hauptperson.global_position.x - 480.0) < 2.0, "er läuft zu früh los")
	var dachte := ""
	for i in 60 * 5:
		await get_tree().physics_frame
		if not gedanken.jetzt.is_empty():
			dachte = gedanken.jetzt
	pruefe(hauptperson.global_position.x > 560.0 and dachte == "Ich geh mal weiter.", "er geht nicht von selbst: x %.0f, denkt „%s“" % [hauptperson.global_position.x, dachte])
	await _halte("links", 60)
	var x := hauptperson.global_position.x
	await _halte("links", 60)
	pruefe(x - hauptperson.global_position.x > 30.0 and x - hauptperson.global_position.x < 65.0, "zurück geht es nicht schwerer: %.0f" % (x - hauptperson.global_position.x))
	await _zu(gebiet)
	gebiet = await _oeffne("forst")
	await _stelle(gebiet.hauptperson, 300.0, 200.0)
	await _bilder(60 * 8)
	pruefe(absf(gebiet.hauptperson.global_position.x - 300.0) < 2.0, "ohne Faden geht er von selbst")
	await _zu(gebiet)


## Öffnet die Häuser. Der Jäger steht dort, wo er stehen soll, und die Hunde sind weit weg.
func _haus(x: float, y: float) -> Gebiet:
	var gebiet := await _oeffne("haeuser")
	(gebiet.get_node("Tageslauf") as Tageslauf).steht = true
	(gebiet.get_node("Figuren/Rudel") as Rudel).pause = true
	var jaeger: Jaeger = gebiet.get_node("Figuren/Jaeger")
	_setze_jaeger(jaeger, x, y)
	return gebiet


func _setze_jaeger(jaeger: Jaeger, x: float, y: float) -> void:
	var heim := jaeger.lager
	jaeger.lager = Vector2(x, y)
	jaeger.neuer_tag()
	jaeger.lager = heim


## Er hört Rennen und Scherben, Schleichen und Stillstehen nicht. Vor dem Sprung duckt er sich.
func _jaeger() -> void:
	for fall: Array in [["schleichen", false], ["steht", false], ["laeuft", true], ["scherben", true]]:
		seed(_grundsaat + 11)
		var gebiet := await _haus(3010.0, 200.0)
		var hauptperson := gebiet.hauptperson
		var jaeger: Jaeger = gebiet.get_node("Figuren/Jaeger")
		await _stelle(hauptperson, 2850.0 if fall[0] == "scherben" else 2920.0, 200.0)
		_setze_jaeger(jaeger, 3010.0, 200.0)
		var gehoert := false
		var geduckt := -1
		var gesprungen := -1
		if fall[0] == "schleichen":
			Input.action_press("ducken")
		if fall[0] != "steht":
			Input.action_press("rechts")
		for i in 170:
			await get_tree().physics_frame
			if fall[0] == "laeuft" and i % 40 == 39:
				Input.action_release("rechts" if i % 80 == 39 else "links")
				Input.action_press("links" if i % 80 == 39 else "rechts")
			gehoert = gehoert or jaeger.tut == Jaeger.HORCHT
			if geduckt < 0 and jaeger.tut == Jaeger.DUCKT:
				geduckt = i
			if gesprungen < 0 and geduckt >= 0 and jaeger.tut == Jaeger.SPRINGT:
				gesprungen = i
		pruefe(gehoert == fall[1], "%s: gehört %s" % [fall[0], gehoert])
		pruefe(gesprungen < 0 or gesprungen - geduckt >= 40, "er springt ohne Warnung, nach %d Bildern" % (gesprungen - geduckt))
		await _zu(gebiet)
	# Wer stehen bleibt und nicht gehört wird, den findet er nur durch Berühren. In der Tür findet er ihn nie.
	for tuer: bool in [false, true]:
		var gebiet := await _haus(3060.0, 200.0)
		var hauptperson := gebiet.hauptperson
		var jaeger: Jaeger = gebiet.get_node("Figuren/Jaeger")
		var hatte := [0]
		jaeger.erwischt.connect(func(_r: float) -> void: hatte[0] += 1)
		await _stelle(hauptperson, 2970.0, 200.0)
		if tuer:
			await _druck("hochziehen")
			await _bilder(4)
			pruefe(hauptperson.zustand == Hauptperson.VERSTECKT, "er tritt nicht in die Tür")
		for i in 9:
			jaeger.hoeren_bei(Vector2(2970.0, 200.0), 600.0)
			await _bilder(60)
		pruefe((hatte[0] > 0) == (not tuer), "Tür %s, erwischt %d Mal" % [tuer, hatte[0]])
		if not tuer:
			await _bilder(60 * 9)
			var bett: Node2D = gebiet.get_node("Welt/Bett3")
			pruefe(absf(hauptperson.global_position.x - bett.global_position.x) < 8.0 and Spielstand.tag == 2, "er wacht nicht im kleinen Haus auf: %s" % hauptperson.global_position)
		await _zu(gebiet)


## Licht hält ihn fern: die Stehlampe und die Fackel. Ist die Fackel aus, kommt er wieder.
func _licht() -> void:
	for fall: String in ["lampe", "fackel"]:
		seed(_grundsaat + 21)
		var gebiet := await _haus(3010.0, 138.0)
		var hauptperson := gebiet.hauptperson
		var jaeger: Jaeger = gebiet.get_node("Figuren/Jaeger")
		var hatte := [0]
		jaeger.erwischt.connect(func(_r: float) -> void: hatte[0] += 1)
		var x := 3372.0 if fall == "lampe" else 3070.0
		if fall == "fackel":
			var stock: Stock = gebiet.get_node("Welt/Stock2")
			await _stelle(hauptperson, x, 138.0)
			await _druck("hochziehen")
			await _bilder(4)
			pruefe(stock.getragen(), "er hebt den Stock nicht auf")
			stock.anzuenden()
		else:
			await _stelle(hauptperson, x, 138.0)
		_setze_jaeger(jaeger, x - 200.0 if fall == "lampe" else x - 90.0, 138.0)
		var naechster := INF
		for i in 60 * 14:
			await get_tree().physics_frame
			if i % 50 == 0:
				jaeger.hoeren_bei(hauptperson.global_position, 900.0)
			if i > 60 and absf(jaeger.global_position.y - hauptperson.global_position.y) < 30.0:
				naechster = minf(naechster, absf(jaeger.global_position.x - hauptperson.global_position.x))
		pruefe(hatte[0] == 0 and naechster > 34.0, "%s: er kommt bis auf %.0f heran, erwischt %d Mal" % [fall, naechster, hatte[0]])
		await _zu(gebiet)


## Am Ofen wird der Stock zur Fackel. Sie brennt eine Minute, Wasser löscht sie. Hunde bleiben auf Abstand.
func _stock() -> void:
	var gebiet := await _haus(3000.0, 76.0)
	var hauptperson := gebiet.hauptperson
	var stock: Stock = gebiet.get_node("Welt/Stock1")
	await _stelle(hauptperson, stock.global_position.x + 7.0, 200.0)
	await _druck("hochziehen")
	await _bilder(4)
	pruefe(stock.getragen() and hauptperson.haelt_stock, "er hebt den Stock nicht auf")
	await _stelle(hauptperson, 2250.0, 200.0)
	await _druck("hochziehen")
	await _bilder(4)
	pruefe(stock.brennt > 55.0, "am Ofen wird er nicht zur Fackel")
	Input.action_press("ducken")
	await _bilder(20)
	await _druck("hochziehen")
	await _bilder(30)
	Input.action_release("ducken")
	pruefe(stock.liegt() and not hauptperson.haende_voll, "geduckt legt er ihn nicht hin")
	await _stelle(hauptperson, stock.global_position.x + 7.0, 200.0)
	await _druck("hochziehen")
	await _bilder(4)
	# Durch das Tropfwasser
	await _stelle(hauptperson, 3408.0, 138.0)
	await _halte("rechts", 30)
	pruefe(stock.brennt <= 0.0 and stock.getragen(), "das Wasser löscht sie nicht")
	# Vor dem Stock hat der Hund Respekt, von hinten nicht. Ein Schlag vertreibt ihn.
	var rudel: Rudel = gebiet.get_node("Figuren/Rudel")
	var hund: Rudelhund = gebiet.get_node("Figuren/Rudel/Streuner1")
	await _stelle(hauptperson, 2400.0, 200.0)
	hund.global_position = Vector2(2480.0, 199.0)
	hund.hunger = 1.0
	hund.gewahr = 1.2
	(gebiet.get_node("Figuren/Rudel/Streuner2") as Node2D).global_position = Vector2(2760.0, 199.0)
	rudel.pause = false
	hauptperson.blick = 1.0
	var gebissen := [0]
	rudel.erwischt.connect(func(_r: float) -> void: gebissen[0] += 1)
	for i in 420:
		await get_tree().physics_frame
		hund.gewahr = 1.2
	pruefe(gebissen[0] == 0, "der Stock hält den Hund nicht ab")
	stock.bricht = 1.0
	hund.global_position = Vector2(hauptperson.global_position.x + 28.0, 199.0)
	await _druck("hochziehen")
	await _bilder(24)
	pruefe(hund.angst > 0.5, "der Schlag erschreckt ihn nicht")
	pruefe(not stock.getragen() and not hauptperson.haende_voll, "der Stock ist nicht gebrochen")
	await _zu(gebiet)


## Alle Wege durch die Häuser sind mit den vorhandenen Bewegungen zu schaffen, und der Jäger findet überall hin.
func _stockwerke() -> void:
	var gebiet := await _haus(3000.0, 76.0)
	var hauptperson := gebiet.hauptperson
	var jaeger: Jaeger = gebiet.get_node("Figuren/Jaeger")
	jaeger.pause = true
	for l: Array in [["Leiter1", 200.0, 138.0], ["Leiter2", 200.0, 138.0], ["Leiter3", 138.0, 76.0], ["Leiter4", 200.0, 138.0], ["Leiter5", 138.0, 76.0], ["Leiter6", 200.0, 76.0]]:
		var leiter: Leiter = gebiet.get_node("Welt/" + l[0])
		await _stelle(hauptperson, leiter.global_position.x, l[1])
		await _halte("hochziehen", 200)
		await _bilder(20)
		pruefe(absf(hauptperson.global_position.y - l[2]) < 2.0, "%s führt nicht hinauf: %s" % [l[0], hauptperson.global_position])
	# Unter dem Schutt geht es nur geduckt.
	await _stelle(hauptperson, 3500.0, 200.0)
	await _halte("rechts", 80)
	pruefe(hauptperson.global_position.x < 3524.0, "aufrecht kommt er durch die Engstelle: %.0f" % hauptperson.global_position.x)
	Input.action_press("ducken")
	await _halte("rechts", 260)
	Input.action_release("ducken")
	pruefe(hauptperson.global_position.x > 3622.0, "geduckt kommt er nicht durch die Engstelle: %.0f" % hauptperson.global_position.x)
	# Oben hinüber und unten durch die Türen
	for y: float in [138.0, 76.0]:
		await _stelle(hauptperson, 3060.0, y)
		Input.action_press("rechts")
		for i in 400:
			await get_tree().physics_frame
			if hauptperson.global_position.x > 3320.0:
				break
		Input.action_release("rechts")
		pruefe(hauptperson.global_position.x > 3300.0 and absf(hauptperson.global_position.y - y) < 2.0, "auf %.0f kommt er nicht hinüber: %s" % [y, hauptperson.global_position])
	jaeger.pause = false
	for ziel: Vector2 in [Vector2(2700, 200), Vector2(3700, 200), Vector2(3700, 138), Vector2(2720, 76), Vector2(3600, 76), Vector2(2800, 138)]:
		var da := false
		await _stelle(hauptperson, 2200.0, 200.0)
		for i in 60 * 30:
			if i % 40 == 0:
				jaeger.hoeren_bei(ziel, 9999.0)
			await get_tree().physics_frame
			if jaeger.global_position.distance_to(ziel) < 60.0:
				da = true
				break
		pruefe(da, "der Jäger kommt nicht nach %s, er ist bei %s" % [ziel, jaeger.global_position])
	await _zu(gebiet)


## Ein Hund, der ihm zu nah kommt, wird geholt. Danach ist es eine Weile still, und am nächsten Tag ist er wieder da.
func _hundejagd() -> void:
	seed(_grundsaat + 31)
	var gebiet := await _haus(2830.0, 200.0)
	var hauptperson := gebiet.hauptperson
	var jaeger: Jaeger = gebiet.get_node("Figuren/Jaeger")
	var rudel: Rudel = gebiet.get_node("Figuren/Rudel")
	var hund: Rudelhund = gebiet.get_node("Figuren/Rudel/Streuner1")
	await _stelle(hauptperson, 2200.0, 200.0)
	rudel.pause = false
	for i in 60 * 12:
		if not hund.fort and i % 30 == 0:
			hund.global_position = Vector2(jaeger.global_position.x - 50.0, 199.0) if jaeger.global_position.y > 199.0 else Vector2(2760.0, 199.0)
		if i % 60 == 0:
			hund.bellt()
		await get_tree().physics_frame
		if hund.fort:
			break
	pruefe(hund.fort and jaeger.geholt_zahl == 1, "er holt sich den Hund nicht")
	var frisst := false
	for i in 60 * 20:
		await get_tree().physics_frame
		frisst = frisst or jaeger.tut == Jaeger.FRISST
	pruefe(frisst and jaeger.global_position.distance_to(jaeger.lager) < 30.0, "er bringt ihn nicht ins Lager: %s" % jaeger.global_position)
	pruefe(jaeger.gefahr() == 0.0, "mit vollem Maul ist er noch gefährlich")
	rudel.neuer_tag()
	await _bilder(5)
	pruefe(not hund.fort and hund.visible and hund.global_position.y > 150.0, "am nächsten Tag fehlt der Hund")
	await _zu(gebiet)
	# Lärmt es immer an derselben Ecke und nie ist jemand da, geht es wieder seiner Wege.
	seed(_grundsaat + 21)
	var ort := await _haus(3400.0, 138.0)
	var tier: Jaeger = ort.get_node("Figuren/Jaeger")
	await _stelle(ort.hauptperson, 2300.0, 200.0)
	_setze_jaeger(tier, 3400.0, 138.0)
	var gesehen := false
	var weg := false
	for i in 60 * 60:
		if i % 150 == 0:
			get_tree().call_group("lauscher", "hoeren", 3700.0, 400.0)
		await get_tree().physics_frame
		gesehen = gesehen or absf(tier.global_position.x - 3700.0) < 60.0
		weg = weg or (gesehen and tier.global_position.x < 3480.0)
	pruefe(gesehen, "er sieht beim Lärm nicht nach")
	pruefe(weg, "er bleibt für immer beim Lärm: x=%.0f" % tier.global_position.x)


## Jeder Ort hat seine Musik, sie macht Pausen und schweigt, wenn etwas nah ist. Drinnen hallt es, draußen bleibt draußen.
func _klang() -> void:
	var hall: AudioEffectReverb = AudioServer.get_bus_effect(AudioServer.get_bus_index("Effekte"), 0)
	var wand: AudioEffectLowPassFilter = AudioServer.get_bus_effect(AudioServer.get_bus_index("Umgebung"), 0)
	pruefe(AudioServer.get_bus_effect(0, AudioServer.get_bus_effect_count(0) - 1) is AudioEffectHardLimiter, "am Ausgang fehlt der Begrenzer")
	pruefe(not AudioServer.is_bus_effect_enabled(0, 0), "es klingt wie unter Wasser")
	for name: String in ["aufbruch", "wald", "leere", "forst", "verfall", "haeuser", "stadt", "neubau", "land", "sumpf", "versunken", "gebirge", "tal"]:
		pruefe(ResourceLoader.exists("res://assets/sounds/musik_%s.ogg" % name), "kein Stück für %s" % name)
	var gebiet := await _oeffne("aufbruch")
	await _bilder(40)
	pruefe(Klang.musik_laeuft() == "", "die Musik fängt sofort an")
	await _bilder(260)
	pruefe(Klang.musik_laeuft() == "musik_aufbruch", "am Morgen kommt keine Musik: %s" % Klang.musik_laeuft())
	gebiet.free()
	gebiet = await _haus(3700.0, 200.0)
	(gebiet.get_node("Figuren/Jaeger") as Jaeger).pause = true
	await _stelle(gebiet.hauptperson, 2500.0, 200.0)
	await _bilder(200)
	pruefe(Klang.musik_laeuft() == "", "wo der Jäger ist, spielt Musik: %s" % Klang.musik_laeuft())
	pruefe(wand.cutoff_hz > 15000.0, "auf der Straße klingt es wie im Haus: %.0f" % wand.cutoff_hz)
	var draussen := hall.wet
	await _stelle(gebiet.hauptperson, 2900.0, 200.0)
	await _bilder(150)
	pruefe(wand.cutoff_hz < 2500.0 and hall.wet > draussen, "im Haus klingt es wie draußen: %.0f" % wand.cutoff_hz)


func _stadt_auf(einstieg := "") -> Gebiet:
	Spielstand.frei = true
	var stadt: Gebiet = (load("res://gebiete/stadt.tscn") as PackedScene).instantiate()
	stadt.einstieg = einstieg
	add_child(stadt)
	for b in get_tree().get_nodes_in_group("bewohner"):
		(b as Npc).gesprochen = true
	await _bilder(20)
	return stadt


## Sein Zimmer: Licht aus, hinlegen, und es ist wieder derselbe Abend, mit Licht.
func _daheim() -> void:
	Spielstand.neu_beginnen()
	_traumlos()
	var stadt := await _stadt_auf()
	var er := stadt.hauptperson
	var zimmer: Wohnung = stadt.get_node("Welt/Daheim/Zimmer")
	var daheim: Daheim = stadt.get_node("Welt/Daheim")
	var haus: Sprite2D = stadt.get_node("Welt/Haus11")
	var spinne: Spinne = stadt.get_node("Welt/Daheim/Spinne")
	var weiter: Array[String] = []
	stadt.weiter.connect(func(wohin: String, _a: Color, _b: float, _c: float) -> void: weiter.append(wohin))
	# Solange zu ist, kann er drinnen nichts anfassen, auch nicht das Bett.
	await _stelle(er, 2016.0, 200.0)
	await _druck("hochziehen")
	await _bilder(20)
	pruefe(er.zustand == Hauptperson.FREI and not zimmer.drin, "er kommt durch die Wand ins Bett")
	pruefe(not spinne.visible, "die Spinne ist von draußen zu sehen")
	await _stelle(er, 1951.0, 200.0)
	await _druck("hochziehen")
	await _bilder(50)
	pruefe(zimmer.ganz_offen(), "seine Tür geht nicht auf")
	pruefe(daheim.licht and spinne.visible, "daheim brennt kein Licht, oder die Spinne fehlt")
	var hell := haus.texture
	await _stelle(er, 1932.0, 200.0)
	await _druck("hochziehen")
	await _bilder(30)
	pruefe(not daheim.licht and haus.texture != hell, "das Licht geht nicht aus")
	# Decke, Wecker und Tasse stehen auf Stuhl und Tisch.
	for name: String in ["Decke", "Wecker", "Tasse"]:
		var m: Moebel = stadt.get_node("Welt/" + name)
		pruefe(m.drin and m.global_position.y < 190.0, name + " liegt am Boden: %s" % m.global_position)
	await _stelle(er, 2016.0, 200.0)
	await _druck("hochziehen")
	for i in 60 * 8:
		await get_tree().physics_frame
		if not weiter.is_empty():
			break
	pruefe(weiter == (["daheim"] as Array[String]), "nach dem Einschlafen kommt: %s" % [weiter])
	pruefe(Spielstand.schlaf_szene == "daheim", "der Schlafplatz ist nicht gemerkt: " + String(Spielstand.schlaf_szene))
	stadt.queue_free()
	await _bilder(3)
	var vorher: int = Spielstand.abende
	stadt = await _stadt_auf("daheim")
	er = stadt.hauptperson
	daheim = stadt.get_node("Welt/Daheim")
	pruefe(Spielstand.abende == vorher + 1, "es ist kein neuer Abend")
	pruefe(daheim.licht, "am nächsten Abend ist das Licht noch aus")
	pruefe(er.zustand == Hauptperson.GEFUEHRT and er.global_position.y < 190.0, "er liegt nicht im Bett: %s" % er.global_position)
	for i in 60 * 12:
		await get_tree().physics_frame
		if er.steuerbar and er.zustand == Hauptperson.FREI:
			break
	pruefe(er.steuerbar and absf(er.global_position.y - 200.0) < 2.0, "er steht nicht auf: %s" % er.global_position)
	await _bilder(60 * 3)
	pruefe((stadt.get_node("Gedanken") as Gedanken).jetzt == "das hab ich doch … aus. gemacht", "er wundert sich nicht über das Licht")
	Spielstand.neu_beginnen()
	await _zu(stadt)


## Zweimal bekommt er den Ball, dann nie wieder. Nimmt er ihn mit, werfen sie ohne Ball weiter.
func _zuwerfen() -> void:
	Spielstand.neu_beginnen()
	var stadt := await _stadt_auf()
	var er := stadt.hauptperson
	var spiel: Zuwerfen = stadt.get_node("Figuren/Zuwerfen")
	var ball: Wurfding = stadt.get_node("Figuren/Wurfball")
	await _bilder(60 * 4)
	pruefe(spiel.bekommen == 0 and not er.haende_voll, "er bekommt den Ball, ohne dazustehen")
	await _stelle(er, -215.0, 200.0)
	for mal in 2:
		for i in 60 * 8:
			await get_tree().physics_frame
			if spiel.er_hat_ihn():
				break
		pruefe(spiel.er_hat_ihn() and er.haende_voll, "beim %d. Mal bekommt er den Ball nicht" % (mal + 1))
		er.blick = 1.0 if mal == 0 else -1.0
		await _bilder(20)
		await _druck("hochziehen")
		await _bilder(70)
		pruefe(not er.haende_voll and not ball.liegt() and not spiel.ohne_ball, "sein Wurf kommt nicht an")
	await _bilder(60 * 14)
	pruefe(spiel.bekommen == 2 and not er.haende_voll, "er bekommt den Ball öfter als zweimal")
	stadt.queue_free()
	await _bilder(3)
	# Am nächsten Abend genauso. Diesmal läuft er mit dem Ball weg.
	Spielstand.neuer_abend()
	stadt = await _stadt_auf()
	er = stadt.hauptperson
	spiel = stadt.get_node("Figuren/Zuwerfen")
	ball = stadt.get_node("Figuren/Wurfball")
	pruefe(spiel.bekommen == 0, "am nächsten Abend zählen die Würfe von gestern")
	await _stelle(er, -215.0, 200.0)
	for i in 60 * 8:
		await get_tree().physics_frame
		if spiel.er_hat_ihn():
			break
	await _gehe(er, 60.0)
	await _bilder(60)
	pruefe(spiel.ohne_ball and er.haende_voll and ball.getragen(), "sie werfen nicht ohne Ball weiter")
	var kind: Npc = stadt.get_node("Figuren/KindZopf")
	var warf := false
	for i in 60 * 5:
		await get_tree().physics_frame
		warf = warf or kind.koerper.animation == &"zuwerfen"
	pruefe(warf, "ohne Ball hört das Kind auf zu werfen")
	# Legt er ihn wieder hin, holt ihn eins der beiden.
	await _stelle(er, -200.0, 200.0)
	await _halte("ducken", 6)
	Input.action_press("ducken")
	await _druck("hochziehen")
	Input.action_release("ducken")
	await _bilder(60 * 8)
	pruefe(not spiel.ohne_ball and not ball.liegt(), "den zurückgelegten Ball holt niemand")
	Spielstand.neu_beginnen()
	await _zu(stadt)


## Der Hund bringt den Stock zurück, so oft man will.
func _stadthund() -> void:
	Spielstand.neu_beginnen()
	var stadt := await _stadt_auf()
	var er := stadt.hauptperson
	var hund: Stadthund = stadt.get_node("Welt/Entdeckungen/Hund")
	var stock: Wurfding = stadt.get_node("Welt/Entdeckungen/Stoeckchen")
	for mal in 5:
		await _stelle(er, stock.global_position.x, 200.0)
		await _druck("hochziehen")
		await _bilder(4)
		pruefe(stock.getragen(), "der Stock lässt sich beim %d. Mal nicht aufheben" % (mal + 1))
		er.blick = 1.0 if mal % 2 == 0 else -1.0
		await _druck("hochziehen")
		for i in 60 * 9:
			await get_tree().physics_frame
			if hund.gebracht == mal + 1 and stock.liegt():
				break
		pruefe(hund.gebracht == mal + 1, "beim %d. Mal bringt der Hund den Stock nicht" % (mal + 1))
		pruefe(absf(stock.global_position.x - er.global_position.x) < 40.0, "der Stock liegt weit weg: %s" % stock.global_position)
	# Hingelegt ist nicht geworfen.
	await _stelle(er, stock.global_position.x, 200.0)
	await _druck("hochziehen")
	await _halte("ducken", 6)
	Input.action_press("ducken")
	await _druck("hochziehen")
	Input.action_release("ducken")
	await _bilder(60)
	pruefe(not hund.bringt_gerade() and hund.gebracht == 5, "der Hund holt auch, was nur hingelegt ist")
	await _bilder(60 * 16)
	pruefe(hund.liegt() and absf(hund.global_position.x - 1742.0) < 3.0, "der Hund legt sich nicht wieder hin: %s" % hund.global_position)
	await _zu(stadt)


## Der Topf fällt jeden Abend an derselben Stelle. Wer darunter steht, hat ihn.
func _blumentopf() -> void:
	Spielstand.neu_beginnen()
	var stadt := await _stadt_auf()
	var er := stadt.hauptperson
	var topf: Blumentopf = stadt.get_node("Welt/Entdeckungen/Blumentopf")
	await _bilder(60)
	pruefe(not topf.zerbrochen, "der Topf fällt, ohne dass jemand da ist")
	await _stelle(er, 1120.0, 200.0)
	await _bilder(60 * 3)
	pruefe(topf.zerbrochen and not er.haende_voll and topf.global_position.y == 200.0, "der Topf liegt nicht zerbrochen am Boden")
	stadt.queue_free()
	await _bilder(3)
	stadt = await _stadt_auf("terrasse")
	pruefe((stadt.get_node("Welt/Entdeckungen/Blumentopf") as Blumentopf).zerbrochen, "am selben Abend ist der Topf wieder ganz")
	stadt.queue_free()
	await _bilder(3)
	Spielstand.neuer_abend()
	stadt = await _stadt_auf()
	er = stadt.hauptperson
	topf = stadt.get_node("Welt/Entdeckungen/Blumentopf")
	pruefe(not topf.zerbrochen and topf.visible, "am nächsten Abend steht kein Topf da")
	await _stelle(er, 1149.0, 200.0)
	await _bilder(60 * 3)
	pruefe(topf.gefangen and er.haende_voll and not topf.zerbrochen, "er fängt den Topf nicht")
	Spielstand.neu_beginnen()
	await _zu(stadt)


## Fängt er den Ball vor der Grenze ab, ist es für das Kind noch derselbe.
func _ball_halten() -> void:
	Spielstand.neu_beginnen()
	Spielstand.abende = 1
	var stadt := await _stadt_auf()
	var er := stadt.hauptperson
	var ball: Ball = stadt.get_node("Figuren/Ball")
	var spiel: Ballspiel = stadt.get_node("Ballspiel")
	await _stelle(er, 2300.0, 200.0)
	for i in 60 * 12:
		await get_tree().physics_frame
		if i % 6 == 0:
			await _druck("hochziehen")
		if ball.getragen():
			break
	pruefe(ball.getragen(), "er bekommt den Ball nicht zu fassen")
	await _gehe(er, 2262.0, true)
	await _bilder(60 * 4)
	pruefe(spiel.gerettet and not ball.getragen(), "das Kind nimmt den Ball nicht")
	await _stelle(er, 2340.0, 200.0)
	await _bilder(60 * 8)
	pruefe(ball.global_position.x < 2280.0 and not spiel.spielt_ohne_ball(), "der Ball fliegt am selben Abend noch einmal weg: %s" % ball.global_position)
	Spielstand.neu_beginnen()
	await _zu(stadt)


## Was er in der Hand hat, kommt mit hinüber. Dort bleibt es, daheim ist es am nächsten Abend trotzdem wieder da.
func _mitnehmen() -> void:
	Spielstand.neu_beginnen()
	_traumlos()
	var stadt := await _stadt_auf()
	var er := stadt.hauptperson
	await _stelle(er, 1951.0, 200.0)
	await _druck("hochziehen")
	await _bilder(50)
	await _stelle(er, 1966.0, 200.0)
	await _druck("hochziehen")
	await _bilder(5)
	pruefe((stadt.get_node("Welt/Decke") as Moebel).getragen, "die Decke lässt sich nicht nehmen")
	stadt.weiter.emit("neubau", Color.BLACK, 0.1, 0.1)
	stadt.queue_free()
	await _bilder(3)
	var neubau: Gebiet = (load("res://gebiete/neubau.tscn") as PackedScene).instantiate()
	(neubau.get_node("Ablauf") as Neubau).ueberfall = Vector2(90000, 90001)
	add_child(neubau)
	await _bilder(60)
	er = neubau.hauptperson
	er.steuerbar = true
	var decke: Moebel = neubau.get_node("Welt/Mitgebracht0")
	pruefe(decke.getragen and er.haende_voll, "drüben hat er die Decke nicht mehr in der Hand")
	var weiter: Array[String] = []
	neubau.weiter.connect(func(wohin: String, _a: Color, _b: float, _c: float) -> void: weiter.append(wohin))
	var wohnung: Wohnung = neubau.get_node("Welt/Wohnung")
	await _bilder(80)
	await _stelle(er, 1290.0, 201.0)
	await _druck("hochziehen")
	await _bilder(50)
	pruefe(wohnung.ganz_offen() and decke.getragen, "mit vollen Händen geht die Tür nicht auf")
	await _stelle(er, 1320.0, 201.0)
	er.blick = 1.0
	await _druck("hochziehen")
	await _bilder(5)
	pruefe(not decke.getragen and decke.drin and decke.texture.get_width() > 20, "die Decke liegt nicht ausgebreitet da")
	await _druck("ducken")
	for i in 60 * 8:
		await get_tree().physics_frame
		if not weiter.is_empty():
			break
	pruefe(weiter == (["wohnung"] as Array[String]), "auf der Decke schläft er nicht ein: %s" % [weiter])
	neubau.queue_free()
	await _bilder(3)
	neubau = (load("res://gebiete/neubau.tscn") as PackedScene).instantiate()
	neubau.einstieg = "wohnung"
	add_child(neubau)
	er = neubau.hauptperson
	await _bilder(60)
	for i in 60 * 12:
		await get_tree().physics_frame
		if er.steuerbar and er.zustand == Hauptperson.FREI:
			break
	pruefe(er.steuerbar and absf(er.global_position.x - 1327.0) < 4.0, "er wacht nicht auf der Decke auf: %s" % er.global_position)
	pruefe((neubau.get_node("Welt/Mitgebracht0") as Moebel).drin, "die Decke liegt nicht mehr in der Wohnung")
	neubau.queue_free()
	await _bilder(3)
	# Drüben ist eine Nacht vergangen, in der Stadt ist es wieder derselbe Abend.
	stadt = await _stadt_auf("terrasse")
	pruefe(Spielstand.abende == 1 and stadt.has_node("Welt/Decke"), "nach der Nacht drüben fehlt daheim die Decke: %d %s" % [Spielstand.abende, stadt.has_node("Welt/Decke")])
	Spielstand.neu_beginnen()
	await _zu(stadt)


## Wer etwas schon einmal gehört hat, kann es beim nächsten Mal selbst sagen. Am selben Abend noch nicht.
func _wissen() -> void:
	Spielstand.neu_beginnen()
	for datei in DirAccess.get_files_at("res://daten/dialoge"):
		var name := datei.get_basename()
		var knoten: Dictionary = Dialog.lies(name)["knoten"]
		for k: String in knoten:
			for a: Dictionary in knoten[k].get("antworten", []):
				if a.has("kennt"):
					pruefe(Spielstand.kennt("%s/%s" % [name, a["kennt"]]) == 0, "%s ist schon am Anfang bekannt" % a["kennt"])
	var stadt := await _stadt_auf()
	var frau: Npc = stadt.get_node("Figuren/Nachbarin")
	var gewaehlt: Array = []
	await _stelle(stadt.hauptperson, frau.global_position.x - 24.0, 200.0)
	for abend in 3:
		frau.gesprochen = true
		pruefe(Dialog.beginne("nachbarin", frau), "am %d. Abend beginnt kein Gespräch" % (abend + 1))
		var texte: Array = []
		for i in 60 * 90:
			await get_tree().physics_frame
			if Dialog.offene_antworten() > 0:
				var da := Array(Dialog.auswahl())
				if texte.is_empty() or texte[-1] != da:
					texte.append(da)
				# Am ersten Abend hält er die Klammern, danach kennt er sie.
				var will := maxi(da.find("Klar."), 0)
				await _druck("bestaetigen" if Dialog.gewaehlte_zeile() == will else "auswahl_runter")
				await _bilder(8)
			if not Dialog.laeuft():
				break
		gewaehlt.append(texte)
		Spielstand.neuer_abend()
	pruefe(gewaehlt[0] != gewaehlt[1], "am zweiten Abend weiß er nicht mehr als am ersten: %s" % [gewaehlt])
	Spielstand.neu_beginnen()
	await _zu(stadt)


## Wo es ihn erwischt hat, wird ihm mulmig. Mit jedem Mal, das er heil vorbeikommt, weniger.
func _mulmig() -> void:
	Spielstand.neu_beginnen()
	var gebiet := await _oeffne("verfall")
	var er := gebiet.hauptperson
	var lauf: Tageslauf = gebiet.get_node("Tageslauf")
	pruefe(lauf.wie_mulmig() == 0.0, "ihm ist mulmig, bevor etwas war")
	Spielstand.welt["angst/verfall"] = [Vector2(900.0, 1.0)] as Array[Vector2]
	gebiet.queue_free()
	await _bilder(3)
	gebiet = (load("res://gebiete/verfall.tscn") as PackedScene).instantiate()
	add_child(gebiet)
	await _bilder(30)
	er = gebiet.hauptperson
	lauf = gebiet.get_node("Tageslauf")
	gebiet.set_process_mode(Node.PROCESS_MODE_DISABLED)
	lauf.steht = true
	(gebiet.get_node("Figuren/Rudel") as Rudel).pause = true
	var werte: Array[float] = []
	for mal in 4:
		er.global_position = Vector2(900.0, er.global_position.y)
		werte.append(lauf.wie_mulmig())
		for x: float in [600.0, 1200.0]:
			er.global_position = Vector2(x, er.global_position.y)
			lauf.wie_mulmig()
	pruefe(werte[0] > 0.2 and werte[0] < 0.3, "an der Stelle ist ihm nicht mulmig: %s" % [werte])
	for i in range(1, 4):
		pruefe(werte[i] < werte[i - 1] or werte[i] == 0.0, "es wird nicht weniger: %s" % [werte])
	pruefe(werte[3] == 0.0 and not (Spielstand.welt["angst/verfall"] as Array).size() > 0, "es hört nie auf: %s" % [werte])
	Spielstand.neu_beginnen()
	await _zu(gebiet)


const TRAEUME := ["bahn", "schirme", "band", "nummer", "zimmer", "treppe", "koffer"]


## Damit kein Traum dazwischenkommt, ist die Nacht nur schwarz.
func _traumlos() -> void:
	Spielstand.welt["traumlos"] = true


func _traum(name: String) -> Node2D:
	var traum := ClassDB.instantiate("Traum") as Node2D
	traum.set("welcher", name)
	add_child(traum)
	for i in 60 * 5:
		await get_tree().physics_frame
		if traum.call("laeuft"):
			break
	pruefe(traum.call("laeuft"), name + ": er fängt nicht an")
	return traum


## Spielt, bis er vorbei ist, und gibt die Sekunden zurück. Ohne Spieler tut niemand etwas.
func _austraeumen(traum: Node2D, spieler: Traumspieler, hoechstens: float) -> float:
	var ende := [false]
	traum.connect("vorbei", func() -> void: ende[0] = true)
	var seit := 0.0
	while not ende[0] and seit < hoechstens:
		await get_tree().physics_frame
		seit += 1.0 / 60.0
		if spieler != null:
			spieler.spiele(traum, 1.0 / 60.0, _taste)
	for t: String in Traumspieler.TASTEN:
		_taste(t, false)
	pruefe(ende[0], "%s: nach %.0f Sekunden noch nicht vorbei, %s" % [traum.get("welcher"), seit, traum.call("stand")])
	return seit


## Jeder Traum lässt sich zu Ende spielen, und danach ist passiert, worum es ging.
func _traeume() -> void:
	for name: String in TRAEUME:
		var traum := await _traum(name)
		var seit := await _austraeumen(traum, Traumspieler.new(), 120.0)
		var s: PackedFloat32Array = traum.call("stand")
		pruefe(seit > 12.0 and seit < 100.0, "%s: dauert %.0f Sekunden" % [name, seit])
		var gut := false
		match name:
			"bahn": gut = s[0] < 40.0 and s[4] > 5.0 and s[1] < 0.2
			"schirme": gut = s[0] == 3.0 and s[5] > 0.0
			"band": gut = s[3] == 2.0 and s[5] > 0.0
			"nummer": gut = s[3] > 0.0 and s[4] > 0.0
			"treppe": gut = s[1] == 0.0 and s[2] == 0.0 and s[4] > 0.0
			"koffer": gut = s[3] <= 3.0 and s[3] > 0.0 and s[4] > 0.0 and s[7] > 0.0
			"zimmer": gut = s[3] == 6.0 and s[4] == 6.0 and s[5] == 6.0
		pruefe(gut, "%s endet anders: %s" % [name, s])
		traum.queue_free()
		await _bilder(2)


## Wer nichts drückt, sitzt in keinem Traum fest.
func _traeume_faul() -> void:
	for name: String in TRAEUME:
		var traum := await _traum(name)
		await _austraeumen(traum, null, 130.0)
		traum.queue_free()
		await _bilder(2)


## Die Regeln dahinter stimmen: Wer drängelt, vertreibt sie. Was man fahren lässt, kommt zerlegt zurück. Die Nummer kommt nie dran.
## Man erkennt sich am Bewegen, auch gedreht. Und von dem Zimmer am Anfang bleibt nichts.
func _traumregeln() -> void:
	var traum := await _traum("bahn")
	await _halte("links", 60 * 14)
	var s: PackedFloat32Array = traum.call("stand")
	pruefe(s[3] >= 2.0, "bahn: wer durchrutscht, vertreibt sie nicht: %s" % s)
	pruefe(s[4] == 0.0, "bahn: sie schläft neben einem Drängler ein: %s" % s)
	traum.queue_free()

	traum = await _traum("nummer")
	await _bilder(60 * 24)
	s = traum.call("stand")
	pruefe(s[2] >= 5.0 and s[3] == 0.0, "nummer: sie zählt nicht weiter: %s" % s)
	await _halte("links", 60 * 1)
	await _druck("hochziehen")
	var neu: PackedFloat32Array = traum.call("stand")
	pruefe(neu[1] > s[1] and neu[2] == 0.0, "nummer: eine neue ist nicht höher: %s" % neu)
	traum.queue_free()

	traum = await _traum("band")
	# Baut ein Haus und lässt es fahren.
	for teil in 3:
		for ziel: float in [167.0, 246.0]:
			for i in 60 * 12:
				s = traum.call("stand")
				if s[2] > 0.0 and s[1] == ziel and absf(s[0] - ziel) < 6.0:
					break
				_taste("rechts", s[0] < ziel - 5.0)
				_taste("links", s[0] > ziel + 5.0)
				await get_tree().physics_frame
			for taste: String in ["links", "rechts"]:
				_taste(taste, false)
			await _druck("hochziehen")
	await _bilder(60 * 17)
	s = traum.call("stand")
	pruefe(s[4] == 1.0 and s[3] == 0.0, "band: es wird nicht zerlegt: %s" % s)
	await _bilder(60 * 8)
	s = traum.call("stand")
	pruefe(s[1] == 167.0 and s[2] > 0.0, "band: die Teile kommen nicht zurück: %s" % s)
	traum.queue_free()

	traum = await _traum("schirme")
	var vorher: PackedFloat32Array = traum.call("stand")
	await _halte("rechts", 60)
	s = traum.call("stand")
	pruefe(s[1] > vorher[1] + 30.0 and absf(s[2] - vorher[2]) < 2.0, "schirme: er folgt nicht: %s" % s)
	var spieler := Traumspieler.new()
	for i in 60 * 60:
		if traum.call("stand")[0] >= 2.0:
			break
		spieler.spiele(traum, 1.0 / 60.0, _taste)
		await get_tree().physics_frame
	for t: String in Traumspieler.TASTEN:
		_taste(t, false)
	await _bilder(5)
	vorher = traum.call("stand")
	await _halte("rechts", 60)
	s = traum.call("stand")
	pruefe(s[2] > vorher[2] + 30.0 and absf(s[1] - vorher[1]) < 2.0, "schirme: in der dritten Runde geht er nicht um ein Viertel gedreht: %s" % s)
	traum.queue_free()
	await _bilder(2)


## Draußen im Viertel: Er legt sich hin, träumt, und danach ist es der nächste Morgen. Im selben Bett kommt derselbe
## Traum wieder, in einem anderen ein neuer, und wenn er alle kennt, wieder ein alter.
func _traumort() -> void:
	Spielstand.neu_beginnen()
	var gebiet := await _oeffne("verfall", 0.6)
	var er := gebiet.hauptperson
	var lauf: Tageslauf = gebiet.get_node("Tageslauf")
	for nacht: Array in [["Bett2", "bahn", true], ["Bett2", "bahn", false], ["Bett1", "band", true]]:
		var bett: Schlafplatz = gebiet.get_node("Welt/" + String(nacht[0]))
		var erwartet: String = nacht[1]
		var tag: int = Spielstand.tag
		await _stelle(er, bett.global_position.x - 20.0, bett.global_position.y)
		await _druck("hochziehen")
		var traum: Node2D = null
		for i in 60 * 14:
			await get_tree().physics_frame
			traum = get_tree().get_first_node_in_group("traum") as Node2D
			if traum != null and traum.call("laeuft"):
				break
		pruefe(traum != null and String(traum.get("welcher")) == erwartet, "im Viertel träumt er nicht von %s" % erwartet)
		if traum == null:
			break
		pruefe(gebiet.get_node("Figuren/Rudel").process_mode == Node.PROCESS_MODE_DISABLED, "während er träumt, laufen die Hunde weiter")
		var spieler := Traumspieler.new()
		for i in 60 * 100:
			if not is_instance_valid(traum) or not traum.is_inside_tree():
				break
			spieler.spiele(traum, 1.0 / 60.0, _taste)
			await get_tree().physics_frame
		for t: String in Traumspieler.TASTEN:
			_taste(t, false)
		var dachte := false
		var gedanken := gebiet.get_node("Gedanken") as Gedanken
		var soll := "war ganz warm … die Schulter" if erwartet == "bahn" else "eins … hab ich behalten"
		for i in 60 * 20:
			await get_tree().physics_frame
			dachte = dachte or gedanken.jetzt == soll
			if (dachte or not nacht[2]) and not lauf.schlaeft:
				break
		pruefe(Spielstand.tag == tag + 1 and er.zustand == Hauptperson.FREI, "nach dem Traum ist nicht der nächste Morgen")
		pruefe(dachte == nacht[2], "nach dem Aufwachen ist nichts mehr davon da: " + erwartet)
		pruefe(gebiet.get_node("Figuren/Rudel").process_mode == Node.PROCESS_MODE_INHERIT, "nach dem Aufwachen stehen die Hunde noch still")
	# Er kennt schon alle und legt sich in ein Bett, in dem er noch nie lag.
	Spielstand.welt.erase("traum_im_bett/verfall/Bett1")
	await _stelle(er, (gebiet.get_node("Welt/Bett1") as Node2D).global_position.x - 20.0, 200.0)
	await _bilder(30)
	await _druck("hochziehen")
	var alter: Node2D = null
	for i in 60 * 14:
		await get_tree().physics_frame
		alter = get_tree().get_first_node_in_group("traum") as Node2D
		if alter != null:
			break
	pruefe(alter != null, "wenn er alle Träume kennt, kommt keiner mehr")
	Spielstand.neu_beginnen()
	await _zu(gebiet)


## Vier Betten im Sumpf, und er kennt schon alle Träume, die dort hingehören, auch in einem älteren Spielstand. Trotzdem ist keine Nacht leer,
## und es kommt jedes Mal ein anderer.
func _traumfolge() -> void:
	Spielstand.neu_beginnen()
	for n: String in ["bahn", "nummer", "band", "schirme", "zimmer"]:
		Spielstand.welt["getraeumt/" + n] = true
	var gebiet := await _oeffne("sumpf", 0.0)
	var er := gebiet.hauptperson
	var lauf: Tageslauf = gebiet.get_node("Tageslauf")
	var kamen: Array[String] = []
	for i in 4:
		var bett: Node2D = gebiet.get_node("Welt/Bett%d" % (i + 1))
		await _stelle(er, bett.global_position.x, bett.global_position.y)
		await _bilder(20)
		await _druck("hochziehen")
		var traum: Node2D = null
		for k in 60 * 14:
			await get_tree().physics_frame
			traum = get_tree().get_first_node_in_group("traum") as Node2D
			if traum != null and traum.call("laeuft"):
				break
		if traum == null:
			kamen.append("nichts")
			break
		kamen.append(String(traum.get("welcher")))
		traum.emit_signal("vorbei")
		for k in 60 * 20:
			await get_tree().physics_frame
			if not lauf.schlaeft:
				break
		await _bilder(30)
	var verschieden := {}
	for n in kamen:
		verschieden[n] = true
	pruefe(kamen.size() == 4 and verschieden.size() == 4 and "nichts" not in kamen and "treppe" not in kamen and "koffer" not in kamen, "im Sumpf träumt er: %s" % [kamen])
	Spielstand.neu_beginnen()
	await _zu(gebiet)


## Das Buch daheim: E schlägt es auf, er blättert, und die letzte Seite träumt er.
func _buch() -> void:
	var roh: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://daten/buch.json"))
	for seite: Dictionary in roh.seiten:
		for wort in TABU:
			pruefe(not String(seite.text).to_lower().contains(wort), "im Buch steht „%s“ auf %s" % [wort, seite.name])
		pruefe(ResourceLoader.exists("res://assets/grafik/traum/seite_%s.png" % seite.name), "die Zeichnung fehlt: " + seite.name)
	Spielstand.neu_beginnen()
	var stadt := await _stadt_auf()
	var er := stadt.hauptperson
	var buch: Sprite2D = stadt.get_node("Welt/Daheim/Buch")
	await _stelle(er, buch.global_position.x, 200.0)
	await _bilder(3)
	pruefe(buch.self_modulate.a == 0.0, "das Buch ist von draußen zu sehen")
	await _stelle(er, 1951.0, 200.0)
	await _druck("hochziehen")
	await _bilder(50)
	await _stelle(er, buch.global_position.x, 200.0)
	await _druck("hochziehen")
	await _bilder(40)
	var offen: Node2D = buch.get("offen")
	pruefe(offen != null and er.zustand == Hauptperson.GEFUEHRT, "das Buch geht nicht auf")
	pruefe(not (stadt.get_node("Welt/Decke") as Moebel).getragen and (stadt.get_node("Welt/Daheim") as Daheim).licht, "beim Lesen nimmt er noch etwas anderes in die Hand")
	var gesehen: Array[String] = [String(offen.call("welche"))]
	for i in 10:
		await _druck("rechts")
		await _bilder(40)
		if not String(offen.call("welche")) in gesehen:
			gesehen.append(String(offen.call("welche")))
	pruefe(gesehen.size() == (roh.seiten as Array).size(), "man sieht nicht alle Seiten: %s" % [gesehen])
	for i in 10:
		if String(offen.call("welche")) == "zimmer":
			break
		await _druck("links")
		await _bilder(40)
	await _druck("hochziehen")
	await _bilder(50)
	pruefe(buch.get("offen") == null and er.zustand == Hauptperson.FREI, "das Buch geht nicht mehr zu")
	await _stelle(er, 2016.0, 200.0)
	await _druck("hochziehen")
	var traum: Node2D = null
	for i in 60 * 12:
		await get_tree().physics_frame
		traum = get_tree().get_first_node_in_group("traum") as Node2D
		if traum != null:
			break
	pruefe(traum != null and String(traum.get("welcher")) == "zimmer", "er träumt nicht, was er gelesen hat")
	Spielstand.neu_beginnen()
	await _zu(stadt)


func _maus(ort: Vector2, druck := false) -> void:
	var weg := InputEventMouseMotion.new()
	weg.position = ort
	get_viewport().push_input(weg, true)
	if druck:
		var e := InputEventMouseButton.new()
		e.button_index = MOUSE_BUTTON_LEFT
		e.pressed = true
		e.position = ort
		get_viewport().push_input(e, true)
	await _bilder(2)


## Oben rechts im Menü liegt das Buch mit den Quellen. Es geht mit Tasten und Maus auf, jede Seite passt, und es verrät nichts.
func _menuebuch() -> void:
	var schrift := (load("res://ui/thema.tres") as Theme).default_font
	var roh: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://daten/quellen.json"))
	var texte: Array = []
	for aussen: String in ["vorn", "hinten"]:
		texte.append_array((roh[aussen] as Dictionary).values())
	# Was zusammengehört, steht beieinander, sonst stimmt die Reihenfolge nicht mehr.
	var teile: Array[String] = []
	for s: Dictionary in roh.seiten:
		if teile.is_empty() or teile[-1] != s.teil:
			pruefe(s.teil not in teile, "„%s“ kommt im Menübuch zweimal" % s.teil)
			teile.append(s.teil)
		texte.append_array([s.teil, s.ort, s.spiel, s.sinn])
		for v: Dictionary in s.von:
			texte.append_array([v.wer, v.was])
		pruefe(ResourceLoader.exists("res://assets/grafik/quellen/%s.png" % s.bild), "das Bild fehlt: " + String(s.bild))
	for t: String in texte:
		for wort in TABU:
			pruefe(not t.to_lower().contains(wort), "im Menübuch steht „%s“: %s" % [wort, t])
		for i in t.length():
			pruefe(t[i] == "|" or schrift.has_char(t.unicode_at(i)), "Zeichen „%s“ fehlt in der Schrift" % t[i])

	Spielstand.neu_beginnen()
	Spielstand.datei = ""
	var haupt: Haupt = (load("res://spiel/haupt.tscn") as PackedScene).instantiate()
	add_child(haupt)
	await _bilder(60 * 4)
	var menue := haupt.get_node("Menue") as Menue
	var buch: Node2D = menue.get_node("Buch")
	var zeichen: Sprite2D = menue.get_node("Zeichen")
	pruefe(zeichen.visible and zeichen.position.x > 400.0 and zeichen.position.y < 40.0 and not buch.visible, "das Buch liegt nicht oben rechts")
	await _ereignis("menue_rechts")
	pruefe(zeichen.frame == 1 and (zeichen.get_node("Name") as Label).visible, "nach rechts kommt man nicht zum Buch")
	await _ereignis("menue_links")
	pruefe(zeichen.frame == 0, "nach links kommt man nicht zurück")
	await _ereignis("menue_hoch")
	pruefe(zeichen.frame == 1, "von oben kommt man nicht weiter zum Buch")
	await _ereignis("menue_ok")
	pruefe(buch.visible and _menuezeilen(haupt) == PackedStringArray(["Zurück"]) and not zeichen.visible, "das Buch geht nicht auf")
	var anzahl: int = buch.call("anzahl")
	pruefe(anzahl == (roh.seiten as Array).size() + 2, "Seiten fehlen: %d" % anzahl)
	for i in anzahl:
		pruefe(buch.get("seite") == i, "Seite %d statt %d" % [buch.get("seite"), i])
		var bis: Vector3 = buch.call("reicht")
		pruefe(maxf(bis.x, bis.y) <= bis.z, "Seite %d ist zu voll: %s" % [i, bis])
		await _ereignis("menue_rechts")
		await _bilder(24)
	pruefe(buch.get("seite") == anzahl - 1, "hinter der letzten Seite geht es weiter")
	await _maus(Vector2(120, 130), true)
	await _bilder(24)
	pruefe(buch.get("seite") == anzahl - 2, "mit der Maus blättert es nicht zurück")
	await _maus(Vector2(360, 130), true)
	await _bilder(24)
	pruefe(buch.get("seite") == anzahl - 1, "mit der Maus blättert es nicht vor")
	await _maus(Vector2(240, 257), true)
	pruefe(not buch.visible and zeichen.frame == 1, "„Zurück“ macht das Buch nicht zu")
	await _maus(Vector2(240, 137))
	pruefe(zeichen.frame == 0, "die Maus kommt vom Buch nicht zur Liste")
	await _maus(zeichen.position + Vector2(13, 10), true)
	pruefe(buch.visible, "ein Klick auf das Zeichen öffnet das Buch nicht")
	await _ereignis("pause")
	pruefe(not buch.visible and menue.visible, "Esc macht das Buch nicht zu")

	# In der Pause gibt es das Buch auch, und das Spiel steht so lange.
	await _ereignis("menue_runter")
	await _ereignis("menue_ok")
	await _bilder(60 * 4)
	pruefe(haupt.aktueller_name == "aufbruch", "„Neues Spiel“ führt nach: " + haupt.aktueller_name)
	await _ereignis("pause")
	await _ereignis("menue_rechts")
	await _ereignis("menue_ok")
	pruefe(buch.visible and get_tree().paused, "in der Pause geht das Buch nicht auf")
	var seite: int = buch.get("seite")
	await _ereignis("menue_links")
	await _bilder(24)
	pruefe(buch.get("seite") == seite - 1, "in der Pause blättert es nicht")
	await _ereignis("pause")
	await _ereignis("pause")
	pruefe(not menue.visible and not get_tree().paused, "vom Buch kommt man nicht zurück ins Spiel")
	haupt.queue_free()
	await _bilder(3)


## Der Automat gibt nach der Uhr. Der Mann davor glaubt an sein Klopfen, und wer oft genug haut, trifft es auch einmal.
func _automat() -> void:
	Spielstand.neu_beginnen()
	var stadt := await _stadt_auf()
	var er := stadt.hauptperson
	var automat := get_tree().get_first_node_in_group("automat") as Node2D
	var wo := automat.global_position.x
	await _stelle(er, wo - 70.0, 200.0)
	await _bilder(60 * 58)
	pruefe(automat.get("gegeben") in [4, 5], "in einer Minute kommen %d Kugeln" % automat.get("gegeben"))
	pruefe(automat.get("geholt") >= 3, "der Mann holt sich nichts: %d" % automat.get("geholt"))
	pruefe(automat.get("getroffen") == 0, "getroffen, ohne dass jemand haut")
	var vorher: int = automat.get("gegeben")
	await _stelle(er, wo, 200.0)
	for i in 28:
		await _druck("hochziehen")
		await _bilder(116)
	var neu: int = automat.get("gegeben") - vorher
	pruefe(neu in [3, 4, 5], "Hauen ändert, wie oft etwas kommt: %d" % neu)
	pruefe(automat.get("getroffen") >= 1, "mit Dauerhauen trifft er es nie")
	pruefe(Spielstand.welt.has("gedacht/automat_hauen"), "er denkt sich nichts dabei")
	await _zu(stadt)


## Vor dem Amt rüttelt einer nach dem anderen, die Reihe bleibt eine Reihe, und wer mit ansteht, kommt nicht dran.
func _schlange() -> void:
	Spielstand.neu_beginnen()
	var stadt := await _stadt_auf()
	var er := stadt.hauptperson
	var schlange := get_tree().get_first_node_in_group("schlange") as Node2D
	var tuer := schlange.global_position.x
	await _stelle(er, tuer - 52.0, 200.0)
	await _bilder(60 * 50)
	pruefe(schlange.get("geruettelt") >= 4, "an der Tür rüttelt kaum jemand: %d" % schlange.get("geruettelt"))
	pruefe(schlange.get("vorgelassen") >= 4, "an ihm geht keiner vorbei: %d" % schlange.get("vorgelassen"))
	pruefe(Spielstand.welt.has("gedacht/schlange_wofuer") and Spielstand.welt.has("gedacht/schlange_dran"), "beim Anstehen fällt ihm nichts auf")
	var orte: Array[float] = []
	for einer in schlange.get_children():
		orte.append((einer as Node2D).global_position.x)
	orte.sort()
	pruefe(orte[0] > tuer - 21.0 * orte.size() and orte[-1] <= tuer + 1.0, "die Schlange ist auseinandergelaufen: %s" % [orte])
	await _stelle(er, tuer + 8.0, 200.0)
	await _druck("hochziehen")
	await _bilder(20)
	pruefe(Spielstand.welt.has("gedacht/schlange_zu"), "er kann nicht selbst an die Tür")
	await _zu(stadt)


## Leer hilft der Eimer nicht. Am Brunnen wird er voll, dann ist das Feuer aus, und am nächsten Abend brennt es wieder.
func _rauch() -> void:
	Spielstand.neu_beginnen()
	var stadt := await _stadt_auf()
	var er := stadt.hauptperson
	var rauch := get_tree().get_first_node_in_group("rauch") as Node2D
	var eimer := get_tree().get_first_node_in_group("eimer") as Node2D
	pruefe(rauch.get("brennt"), "der Mülleimer qualmt nicht")
	await _stelle(er, rauch.global_position.x - 14.0, 200.0)
	await _bilder(60 * 4)
	pruefe(Spielstand.welt.has("gedacht/rauch"), "er wundert sich nicht")
	await _stelle(er, eimer.global_position.x, 200.0)
	await _druck("hochziehen")
	pruefe(eimer.get("getragen") and er.haende_voll, "er hebt den Eimer nicht auf")
	await _stelle(er, rauch.global_position.x - 14.0, 200.0)
	await _druck("hochziehen")
	pruefe(rauch.get("brennt") and not eimer.get("getragen"), "mit einem leeren Eimer geht das Feuer aus")
	await _bilder(20)
	await _stelle(er, eimer.global_position.x, 200.0)
	await _druck("hochziehen")
	await _stelle(er, eimer.get("brunnen"), 200.0)
	await _druck("hochziehen")
	await _bilder(60)
	pruefe(eimer.get("getragen") and eimer.get("voll"), "am Brunnen wird der Eimer nicht voll")
	await _stelle(er, rauch.global_position.x - 14.0, 200.0)
	await _druck("hochziehen")
	await _bilder(60)
	pruefe(not rauch.get("brennt") and not eimer.get("voll"), "das Feuer geht nicht aus")
	await _druck("hochziehen")
	await _bilder(20)
	pruefe(not er.haende_voll, "er wird den Eimer nicht mehr los")
	for morgen: bool in [false, true]:
		stadt.queue_free()
		await _bilder(3)
		if morgen:
			Spielstand.neuer_abend()
		stadt = await _stadt_auf()
		rauch = get_tree().get_first_node_in_group("rauch") as Node2D
		pruefe(rauch.get("brennt") == morgen, "es brennt am selben Abend wieder" if not morgen else "am nächsten Abend brennt es nicht wieder")
	await _zu(stadt)


## Wer immer dasselbe drückt, verliert gegen den Kasten. Später klemmt die Klappe, und wer das andere nimmt, gewinnt alles.
func _raten() -> void:
	var gebiet := await _oeffne("verfall")
	var er := gebiet.hauptperson
	var kasten := get_tree().get_first_node_in_group("ratekasten") as Node2D
	await _stelle(er, kasten.global_position.x - 8.0, kasten.global_position.y)
	await _druck("hochziehen")
	await _bilder(60)
	var spiel: Node2D = kasten.get("spiel")
	pruefe(spiel != null and er.zustand == Hauptperson.GEFUEHRT, "der Ratekasten geht nicht auf")
	if spiel == null:
		await _zu(gebiet)
		return
	for runde in 3:
		var klemmt: bool = spiel.call("klemmt")
		pruefe(klemmt == (runde == 2), "in Runde %d ist die Klappe falsch" % (runde + 1))
		var gewonnen: int = spiel.get("gewonnen")
		var ganz := 0
		for i in 60 * 60:
			if spiel.get("runden") > runde:
				break
			if spiel.call("wartet") and spiel.get("seine") < 12 and spiel.get("meine") < 12:
				await _druck("links" if klemmt and spiel.call("raet_rechts") else "rechts")
				ganz = maxi(ganz, spiel.get("seine") if klemmt else spiel.get("meine"))
			await get_tree().physics_frame
		pruefe(spiel.get("runden") == runde + 1, "Runde %d hört nicht auf" % (runde + 1))
		if klemmt:
			pruefe(spiel.get("gewonnen") == gewonnen + 1 and ganz == 0, "wer sieht, was er rät, verliert trotzdem: %d" % ganz)
			pruefe(spiel.get("eigene") == 0, "der Zettel stimmt nicht, obwohl er immer das andere nimmt")
		else:
			pruefe(spiel.get("gewonnen") == gewonnen and ganz < 9, "immer rechts, und der Kasten merkt es nicht: %d" % ganz)
	await _druck("hochziehen")
	await _bilder(60)
	pruefe(kasten.get("spiel") == null and er.zustand == Hauptperson.FREI, "vom Ratekasten kommt er nicht weg")
	await _zu(gebiet)
