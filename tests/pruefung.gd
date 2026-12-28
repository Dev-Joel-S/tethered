extends Node
## Automatische Prüfungen ohne Bild. Start:
## godot --headless --path . --fixed-fps 60 res://tests/pruefung.tscn
## Nur einzelne Teile, zum Beispiel:  ... res://tests/pruefung.tscn -- --nur=dialoge,stadtrand

var _fehler := 0
var _anzahl := 0


func _ready() -> void:
	var teile := {
		"eingaben": _eingaben, "faden": _faden, "dialoge": _dialoge, "gespraeche": _gespraeche, "stoerungen": _stoerungen,
		"viertel": _viertel, "ausweichen": _ausweichen, "ohne_fuehrung": _ohne_fuehrung, "stadtrand": _stadtrand,
		"neubau": _neubau, "neustart": _neustart,
	}
	var nur: PackedStringArray = []
	for a in OS.get_cmdline_user_args():
		if a.begins_with("--nur="):
			nur = a.trim_prefix("--nur=").split(",")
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


	# Auf den Sturz gibt es genau eine Antwort, danach geht es um Alltägliches.
	var nachbarin: Dictionary = Dialog.lies("nachbarin")["knoten"]
	var wege: Array[String] = []
	for k: String in nachbarin:
		for a: Dictionary in nachbarin[k].get("antworten", []):
			if a["text"] == "Ich bin gestürzt.":
				wege.append(a["weiter"])
	pruefe(wege == (["sturz"] as Array[String]), "der Held kann der Nachbarin nicht vom Sturz erzählen")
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
	var vorher: String = Dialog.knoten
	held.global_position.x = npc.global_position.x + 300.0
	await _bilder(30)
	pruefe(Dialog.pausiert and not held.auswahl_offen, "Weglaufen pausiert das Gespräch nicht")
	held.global_position.x = npc.global_position.x - 40.0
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
	pruefe(held.global_position.x < mauer and held.zustand == Held.FREI, "die Mauer geht auch ohne Wagen")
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


## In der Stadt zeigt nichts den Weg: weder Kamera noch Licht noch Leute. Überall gibt es etwas zu entdecken.
func _ohne_fuehrung() -> void:
	Spielstand.frei = true
	var stadt: Gebiet = (load("res://gebiete/stadt.tscn") as PackedScene).instantiate()
	add_child(stadt)
	await _bilder(100)
	var held := stadt.held
	var anfang := held.global_position.x
	# Bei der Ankunft zieht keine Seite: erst ist niemand im Bild, dann kommt von links und rechts zugleich jemand.
	pruefe(_im_bild(stadt, -1) == 0 and _im_bild(stadt, 1) == 0, "bei der Ankunft steht schon jemand im Bild")
	await _bilder(330)
	pruefe(_im_bild(stadt, -1) == 1 and _im_bild(stadt, 1) == 1, "es kommt nur von einer Seite jemand")
	pruefe(anfang == 90.0 and held.steuerbar and held.automatik == 0.0, "der Held läuft am Anfang von selbst los")
	for richtung: int in [1, -1]:
		await _bilder(40)
		held.global_position.x = -500.0
		stadt.kamera.springen()
		var taste := "rechts" if richtung > 0 else "links"
		Input.action_press(taste)
		var voraus := -99.0
		for i in 150:
			await get_tree().physics_frame
			voraus = maxf(voraus, (stadt.kamera.global_position.x - held.global_position.x) * richtung)
		Input.action_release(taste)
		pruefe(voraus <= 1.0, "die Kamera schaut nach %s %.0f Punkte voraus" % [taste, voraus])
		pruefe(absf(held.global_position.x + 500.0) > 120.0, "nach %s geht es nicht weiter" % taste)
	# Gleich starke Laternen in gleichmäßigem Abstand, sonst kein Licht auf der Straße.
	var lampen: Array[float] = []
	var staerken := {}
	for l: Node in stadt.get_node("Welt").find_children("*", "Licht", true, false):
		if l.name == "Lichtschacht":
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
	# Der alte Mann geht seinen Weg, auch wenn der Held nicht kommt.
	held.global_position.x = 1700.0
	Dialog.beendet.emit("nachbarin")
	await _bilder(480)
	pruefe((stadt.get_node("Figuren/AlterMann") as Node2D).global_position.x > 2450.0, "der alte Mann wartet auf den Helden")
	# Auf die Bank setzt er sich nur, wenn man will.
	var treppe: Treppe = stadt.get_node("Welt/Treppe")
	held.global_position.x = 2416.0
	await _gehe(held, 2700.0, true)
	await _gehe(held, (stadt.get_node("Welt/BankOben") as Node2D).global_position.x - 4.0)
	await _bilder(600)
	pruefe(treppe.drauf and not (stadt.get_node("Ablauf") as Stadt).sitzt(), "der Held setzt sich von selbst")
	stadt.queue_free()
	await _bilder(3)
	Spielstand.neu_beginnen()


## Wie viele Leute links (-1) oder rechts (1) vom Helden im Bild sind.
func _im_bild(stadt: Gebiet, seite: int) -> int:
	var anzahl := 0
	for b in get_tree().get_nodes_in_group("bewohner"):
		var weg := ((b as Node2D).global_position.x - stadt.held.global_position.x) * seite
		anzahl += int(weg > 0.0 and weg < 245.0)
	return anzahl


## Der Ball, das Kind und der alte Mann am Ende der Straße, danach die Treppe bis zur Bank.
func _stadtrand() -> void:
	Spielstand.frei = true
	var stadt: Gebiet = (load("res://gebiete/stadt.tscn") as PackedScene).instantiate()
	add_child(stadt)
	await _bilder(20)
	var held := stadt.held
	var kind: Npc = stadt.get_node("Figuren/Ballkind")
	var mann: Npc = stadt.get_node("Figuren/AlterMann")
	var ball: Ball = stadt.get_node("Figuren/Ball")
	var spiel: Ballspiel = stadt.get_node("Ballspiel")
	var treppe: Treppe = stadt.get_node("Welt/Treppe")
	var bank: Node2D = stadt.get_node("Welt/BankOben")
	# Vor dem Gespräch mit der Nachbarin ist die Treppe zu.
	held.global_position = Vector2(2150.0, 200.0)
	while not spiel.streckt_den_arm() and held.global_position.x < 2425.0:
		await _gehe(held, held.global_position.x + 20.0, true)
	var weiteste := kind.global_position.x
	await _gehe(held, 2430.0, true)
	pruefe(held.global_position.y > 199.0 and not treppe.offen, "die Treppe ist schon vor dem Gespräch offen")
	Dialog.beendet.emit("nachbarin")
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
	await _gehe(held, ball.global_position.x - 8.0)
	await _bilder(60)
	pruefe((stadt.get_node("Welt/Vorderwand") as Sprite2D).self_modulate.a == 0.0, "die Wand vor den Fundstücken bleibt zu")
	await _druck("hochziehen")
	pruefe(ball.getragen(), "der Held hebt den Ball nicht auf")
	await _gehe(held, 3100.0)
	pruefe(held.global_position.x < 2970.0 and held.global_position.y > 199.0, "der Durchgang hat kein Ende")
	# Zurück zum Kind
	await _gehe(held, kind.global_position.x + 12.0)
	pruefe(ball.getragen(), "der Ball geht unterwegs verloren")
	await _druck("hochziehen")
	var geschaut := false
	for i in 120:
		await get_tree().physics_frame
		geschaut = geschaut or spiel.schaut_hin()
	pruefe(geschaut and not ball.getragen(), "das Kind schaut den Ball nicht an")
	await _gehe(held, 2380.0)
	var ort := ball.global_position
	geschaut = false
	for i in 420:
		await get_tree().physics_frame
		geschaut = geschaut or (i > 240 and spiel.schaut_hin())
	pruefe(spiel.spielt_ohne_ball() and not geschaut, "das Kind spielt nach dem Hinschauen nicht ohne Ball weiter")
	pruefe(ball.global_position == ort and absf(ort.x - kind.global_position.x) < 40.0, "der Ball bleibt nicht neben dem Kind liegen")
	# Die Treppe hoch, einmal wieder ganz herunter und noch einmal hoch, dann auf die Bank
	await _gehe(held, 2700.0, true)
	pruefe(absf(held.global_position.y - 72.0) < 0.5, "oben steht der Held auf Höhe %.1f" % held.global_position.y)
	await _gehe(held, 2380.0)
	pruefe(held.global_position.y > 199.0 and not treppe.drauf, "unten steht der Held auf Höhe %.1f" % held.global_position.y)
	await _gehe(held, 2700.0, true)
	var enden: Array[String] = []
	stadt.weiter.connect(func(ziel: String, _f: Color, _a: float, _b: float) -> void: enden.append(ziel))
	await _gehe(held, bank.global_position.x - 6.0)
	await _druck("hochziehen")
	pruefe((stadt.get_node("Ablauf") as Stadt).sitzt(), "der Held setzt sich nicht")
	await _bilder(600)
	pruefe(held.koerper.animation == &"sitzen" and stadt.kamera.zoom.x < 0.95, "die Kamera fährt nicht zurück")
	await _bilder(900)
	pruefe(is_equal_approx(stadt.kamera.zoom.x, 0.32) and enden == (["titel"] as Array[String]), "die Totale endet nicht: Zoom %.2f, %s" % [stadt.kamera.zoom.x, enden])
	stadt.queue_free()
	await _bilder(3)
	pruefe(get_viewport().snap_2d_transforms_to_pixel, "nach der Totalen fehlt das Pixelraster")
	Spielstand.neu_beginnen()


## Der Aufzug, die Laternen und die Tageszeit im neuen Viertel.
func _neubau() -> void:
	Spielstand.frei = true
	var gebiet: Gebiet = (load("res://gebiete/neubau.tscn") as PackedScene).instantiate()
	add_child(gebiet)
	await _bilder(90)
	var held := gebiet.held
	var aufzug: Aufzug = gebiet.get_node("Welt/Aufzug")
	var ablauf: Neubau = gebiet.get_node("Ablauf")
	var mitte := aufzug.global_position.x
	pruefe(gebiet.find_children("*", "Npc", true, false).is_empty(), "im neuen Viertel ist jemand")
	pruefe(gebiet.find_children("*", "Faden", true, false).size() <= 1, "im neuen Viertel hängt ein fremder Faden")
	# Mit einem Stein ruckt der Aufzug nur und kommt zurück.
	held.global_position = Vector2(mitte, 199.0)
	await _bilder(20)
	pruefe(aufzug.auf_der_buehne() and aufzug.steine_im_korb() == 1, "der Held steht nicht auf der Bühne")
	await _druck("hochziehen")
	var hoch := 0.0
	for i in 180:
		await get_tree().physics_frame
		hoch = maxf(hoch, aufzug.stand)
	pruefe(hoch > 2.0 and hoch < 20.0 and aufzug.stand == 0.0, "mit einem Stein steigt der Aufzug bis %.0f und bleibt bei %.0f" % [hoch, aufzug.stand])
	# Von dort kommt er ohne Hilfe wieder auf das Podest.
	await _hinauf(held, mitte - 65.0)
	pruefe(held.global_position.x < mitte - 50.0 and held.global_position.y < 170.0, "er kommt nicht aus dem Schacht, x=%.0f y=%.0f" % [held.global_position.x, held.global_position.y])
	var stein := aufzug.naechster_stein().x
	await _gehe(held, stein)
	await _hin(held, stein)
	await _druck("hochziehen")
	await _bilder(5)
	pruefe(aufzug.traegt_stein(), "er hebt den Stein auf dem Podest nicht auf")
	# Wirft er ihn in den Schacht, ist er nicht verloren.
	await _gehe(held, mitte)
	await _hin(held, mitte)
	await _druck("hochziehen")
	await _bilder(40)
	pruefe(not aufzug.traegt_stein() and absf(aufzug.naechster_stein().x - held.global_position.x) < 12.0, "der abgelegte Stein ist weg")
	await _druck("hochziehen")
	await _bilder(5)
	pruefe(aufzug.traegt_stein(), "er hebt den Stein im Schacht nicht wieder auf")
	await _hinauf(held, mitte - 58.0)
	await _hin(held, mitte - 52.0)
	await _druck("hochziehen")
	await _bilder(5)
	pruefe(aufzug.steine_im_korb() == 2, "der Stein landet nicht im Korb")
	await _gehe(held, aufzug.naechster_stein().x)
	await _hin(held, aufzug.naechster_stein().x)
	await _druck("hochziehen")
	await _gehe(held, mitte - 52.0)
	await _hin(held, mitte - 52.0)
	await _druck("hochziehen")
	await _bilder(5)
	pruefe(aufzug.steine_im_korb() == 3, "es sind %d Steine im Korb" % aufzug.steine_im_korb())
	await _gehe(held, mitte)
	await _hin(held, mitte)
	await _druck("hochziehen")
	for i in 600:
		await get_tree().physics_frame
		if aufzug.stand >= aufzug.hoehe:
			break
	await _bilder(10)
	pruefe(aufzug.stand == aufzug.hoehe and aufzug.auf_der_buehne() and held.global_position.y < 80.0, "der Aufzug bringt ihn nicht hinauf")
	# Und wieder hinunter.
	await _druck("hochziehen")
	for i in 600:
		await get_tree().physics_frame
		if aufzug.stand <= 0.0:
			break
	await _bilder(10)
	pruefe(aufzug.stand == 0.0 and held.global_position.y > 195.0, "der Aufzug bringt ihn nicht wieder hinunter")
	# Springt er unterwegs ab, holt er die Bühne von unten zurück.
	await _druck("hochziehen")
	await _bilder(30)
	held.global_position = Vector2(mitte - 30.0, 199.0)
	await _bilder(420)
	pruefe(aufzug.stand == aufzug.hoehe and held.global_position.y > 195.0, "der Aufzug fährt nicht allein weiter")
	await _gehe(held, mitte)
	await _druck("hochziehen")
	for i in 420:
		await get_tree().physics_frame
	pruefe(aufzug.stand == 0.0 and aufzug.auf_der_buehne(), "der Aufzug lässt sich von unten nicht holen: Stand %.0f, Held %s" % [aufzug.stand, held.global_position])
	# Es wird nur später, auch wenn er umkehrt.
	var zeit := ablauf.tageszeit()
	held.global_position = Vector2(300.0, 199.0)
	await _bilder(10)
	pruefe(ablauf.tageszeit() >= zeit, "die Zeit läuft rückwärts")
	var lampen := get_tree().get_nodes_in_group("lampe")
	pruefe(lampen.size() >= 5 and lampen.all(func(l: Strassenlampe) -> bool: return l.hell() == 0.0), "Laternen brennen schon vor dem Schaltkasten")
	var kasten: Kleinigkeit = gebiet.get_node("Welt/Schaltkasten")
	held.global_position = Vector2(kasten.global_position.x, 199.0)
	await _bilder(20)
	await _druck("hochziehen")
	await _bilder(600)
	var heil := lampen.filter(func(l: Strassenlampe) -> bool: return l.hell() > 0.0).size()
	pruefe(heil >= lampen.size() - 1, "nur %d von %d Laternen gehen an" % [heil, lampen.size()])
	gebiet.queue_free()
	await _bilder(3)
	Spielstand.neu_beginnen()


## Springt an eine Kante und zieht sich hoch, bis diese Stelle erreicht ist.
func _hinauf(held: Held, x: float) -> void:
	var richtung := "rechts" if x > held.global_position.x else "links"
	Input.action_press(richtung)
	for i in 900:
		await get_tree().physics_frame
		if i % 40 == 0 or held.zustand == Held.HAENGT and i % 10 == 0:
			Input.action_press("springen")
		elif i % 10 == 5:
			Input.action_release("springen")
		if (held.global_position.x >= x) == (richtung == "rechts") and held.zustand == Held.FREI:
			break
	Input.action_release("springen")
	Input.action_release(richtung)
	await _bilder(40)


## Stellt sich in kleinen Schritten genau an eine Stelle.
func _hin(held: Held, x: float) -> void:
	for i in 40:
		if absf(held.global_position.x - x) < 5.0:
			break
		var richtung := "rechts" if x > held.global_position.x else "links"
		Input.action_press(richtung)
		await _bilder(3)
		Input.action_release(richtung)
		await _bilder(8)


## Läuft bis zu dieser Stelle, wenn nichts im Weg ist.
func _gehe(held: Held, x: float, hoch := false) -> void:
	var richtung := "rechts" if x > held.global_position.x else "links"
	Input.action_press(richtung)
	if hoch:
		Input.action_press("hochziehen")
	for i in 900:
		await get_tree().physics_frame
		if (held.global_position.x >= x) == (richtung == "rechts"):
			break
	Input.action_release(richtung)
	Input.action_release("hochziehen")
	await _bilder(12)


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
