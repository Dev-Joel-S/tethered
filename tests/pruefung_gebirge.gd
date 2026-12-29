class_name PruefungGebirge
extends RefCounted
## Prüfungen für das Gebirge. Laufen in pruefung.gd mit, zum Beispiel mit --nur=kaelte,eis

var _p: Node


func _init(pruefung: Node) -> void:
	_p = pruefung


func teile() -> Dictionary:
	return {"kaelte": _kaelte, "schneesturm": _schneesturm, "eis": _eis, "ziegenwand": _ziegenwand, "grosser_vogel": _vogel, "bergfeuer": _feuer}


func _auf(gebiet: Gebiet, x: float) -> void:
	var von := Vector2(x, -900.0)
	var strahl := PhysicsRayQueryParameters2D.create(von, von + Vector2(0.0, 1600.0), 1)
	var unten := gebiet.get_world_2d().direct_space_state.intersect_ray(strahl)
	await _p._stelle(gebiet.hauptperson, x, (unten.position as Vector2).y - 1.0 if unten else 200.0)


func _oeffne() -> Gebiet:
	var gebiet: Gebiet = await _p._oeffne("gebirge")
	(gebiet.get_node("Figuren/Vogel") as GrosserVogel).pause = true
	return gebiet


## Oben wird es kalt, in der Höhle wieder warm, und wer erfriert, wacht am Schlafplatz auf.
func _kaelte() -> void:
	var gebiet := await _oeffne()
	var kaelte := gebiet.get_node("Welt/Kaelte") as Kaelte
	await _auf(gebiet, 4300.0)
	await _p._bilder(60 * 8)
	var kalt := kaelte.wert
	_p.pruefe(kalt > 0.05 and kalt < 0.7, "nach acht Sekunden im Schnee ist die Kälte bei %.2f" % kalt)
	var hoehle: Rect2 = kaelte.hoehlen[0]
	await _p._stelle(gebiet.hauptperson, hoehle.get_center().x, hoehle.end.y - 6.0)
	await _p._bilder(60 * 8)
	_p.pruefe(kaelte.wert < kalt * 0.6, "in der Höhle wird ihm nicht warm: %.2f" % kaelte.wert)
	await _auf(gebiet, 4300.0)
	kaelte.wert = 0.99
	var tag: int = Spielstand.tag
	await _p._bilder(60 * 14)
	_p.pruefe(Spielstand.tag > tag and kaelte.wert < 0.5, "wer erfriert, wacht nicht wieder auf: Tag %d, %.2f" % [Spielstand.tag, kaelte.wert])
	await _p._zu(gebiet)


## Wer weiterläuft, kommt an derselben Stelle wieder an. Wer stehen bleibt, sieht auf einmal, wo es langgeht.
func _schneesturm() -> void:
	var gebiet := await _oeffne()
	var ablauf := gebiet.get_node("Ablauf") as Gebirge
	(gebiet.get_node("Welt/Kaelte") as Kaelte).pause = true
	await _auf(gebiet, 5000.0)
	Input.action_press("rechts")
	for i in 60 * 40:
		await _p.get_tree().physics_frame
		if ablauf.runde > 0:
			break
	Input.action_release("rechts")
	_p.pruefe(ablauf.runde > 0 and not ablauf.gefunden, "er läuft nicht im Kreis: Runde %d bei %.0f" % [ablauf.runde, gebiet.hauptperson.global_position.x])
	await _p._bilder(60 * 12)
	_p.pruefe(ablauf.gefunden, "Stehenbleiben hilft nicht")
	await _p._zu(gebiet)


## Das Eis taut nur neben etwas Heißem, und dann bleibt der Weg frei.
func _eis() -> void:
	var gebiet := await _oeffne()
	(gebiet.get_node("Welt/Kaelte") as Kaelte).pause = true
	var wand := _p.get_tree().get_first_node_in_group("eiswand") as Eiswand
	var stock := gebiet.get_node("Welt/Stock1") as Stock
	await _p._stelle(gebiet.hauptperson, wand.global_position.x - 34.0, wand.global_position.y - 1.0)
	await _p._bilder(60 * 7)
	_p.pruefe(wand.getaut < 0.05, "das Eis taut von allein: %.2f" % wand.getaut)
	await _p._stelle(gebiet.hauptperson, stock.global_position.x, stock.global_position.y - 4.0)
	Input.action_press("hochziehen")
	await _p._bilder(6)
	Input.action_release("hochziehen")
	await _p._bilder(60)
	_p.pruefe(gebiet.hauptperson.haelt_stock, "er kann den Stock nicht nehmen")
	stock.brennt = 60.0
	await _p._stelle(gebiet.hauptperson, wand.global_position.x - 34.0, wand.global_position.y - 1.0)
	await _p._bilder(60 * 8)
	_p.pruefe(wand.getaut >= 1.0, "neben der Fackel taut es nicht: %.2f" % wand.getaut)
	await _p._zu(gebiet)


## In jeder Reihe hält ein Sims, der andere ist nur Schnee.
func _ziegenwand() -> void:
	var gebiet := await _oeffne()
	(gebiet.get_node("Welt/Kaelte") as Kaelte).pause = true
	var fest := 0
	var schnee: Bruch = null
	for n in gebiet.get_node("Welt").get_children():
		var x := (n as Node2D).global_position.x if n is Node2D else 0.0
		if x > 3230.0 and x < 3420.0:
			fest += 1 if n is Hindernis and n.name.begins_with("Sims") else 0
			schnee = n as Bruch if n is Bruch else schnee
	_p.pruefe(fest >= 7 and schnee != null, "an der Wand sind %d feste Simse" % fest)
	if schnee != null:
		await _p._stelle(gebiet.hauptperson, schnee.global_position.x, schnee.global_position.y - 6.0)
		await _p._bilder(120)
		_p.pruefe(schnee.gebrochen, "der Schnee trägt ihn")
	await _p._zu(gebiet)


## Der Schatten kommt vor dem Vogel. Unter einem Felsen greift er nicht zu, im Freien schon, und dann wacht er wieder auf.
func _vogel() -> void:
	var gebiet: Gebiet = await _p._oeffne("gebirge")
	(gebiet.get_node("Welt/Kaelte") as Kaelte).pause = true
	var vogel := gebiet.get_node("Figuren/Vogel") as GrosserVogel
	var geholt := [0]
	vogel.erwischt.connect(func(_r: float) -> void: geholt[0] += 1)
	vogel.ziegen_waren_dran = true
	var dach: Rect2 = vogel.deckung[1]
	await _auf(gebiet, 8800.0)
	await _p._stelle(gebiet.hauptperson, dach.get_center().x, dach.end.y - 4.0)
	var unter := vogel.unter_etwas(gebiet.hauptperson.global_position)
	await _p._bilder(60 * 25)
	_p.pruefe(unter and geholt[0] == 0, "unter dem Felsen holt er ihn trotzdem")
	await _auf(gebiet, ((vogel.deckung[0] as Rect2).end.x + dach.position.x) / 2.0)
	var gewarnt := 0
	for i in 60 * 60:
		await _p.get_tree().physics_frame
		gewarnt += 1 if vogel.gefahr() > 0.0 else 0
		if geholt[0] > 0:
			break
	_p.pruefe(geholt[0] == 1, "im Freien kommt er nie, bei x=%.0f" % gebiet.hauptperson.global_position.x)
	_p.pruefe(gewarnt > 90, "er kommt ohne Vorwarnung: %.1f Sekunden" % (gewarnt / 60.0))
	await _p._bilder(60 * 12)
	_p.pruefe(gebiet.hauptperson.is_visible_in_tree() and gebiet.hauptperson.steuerbar, "danach wacht er nicht auf")
	await _p._zu(gebiet)


## Das Feuer in der Höhle hält die Kälte ab und ist am nächsten Tag noch Glut.
func _feuer() -> void:
	var gebiet := await _oeffne()
	var platz := gebiet.get_node("Welt/Feuerplatz") as Feuerplatz
	_p.pruefe(not platz.brennt(), "das Feuer brennt schon")
	platz.rest = 80.0
	await _p._bilder(10)
	_p.pruefe(platz.brennt() and platz.wie_warm() > 0.0, "das Feuer wärmt nicht")
	platz.neuer_tag()
	await _p._bilder(5)
	_p.pruefe(platz.brennt(), "am nächsten Morgen ist alles aus")
	await _p._zu(gebiet)
