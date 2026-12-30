class_name PruefungVersunken
extends RefCounted
## Prüfungen für die versunkene Stadt. Laufen in pruefung.gd mit, zum Beispiel mit --nur=atem,schwarm

const SCHWIMMT := 7

var _p: Node


func _init(pruefung: Node) -> void:
	_p = pruefung


func teile() -> Dictionary:
	return {
		"atem": _atem, "langer_fisch": _langer_fisch, "schwarm": _schwarm, "wasserwerk": _wasserwerk,
		"lichtspiel": _lichtspiel, "schluessel_unten": _schluessel, "leuchten": _leuchten, "am_grund": _am_grund,
	}


func _stelle(gebiet: Gebiet, x: float, y: float, bilder := 20) -> void:
	await _p._stelle(gebiet.hauptperson, x, y)
	await _p._bilder(bilder)


## Hält ihn an einer Stelle im Wasser, so viele Bilder lang. Bricht ab, sobald `bis` zutrifft.
func _halte(gebiet: Gebiet, ort: Callable, bilder: int, bis := func() -> bool: return false) -> bool:
	for i in bilder:
		gebiet.hauptperson.global_position = ort.call()
		gebiet.hauptperson.velocity = Vector2.ZERO
		await _p.get_tree().physics_frame
		if bis.call():
			return true
	return false


## Die Luft reicht für zwanzig Sekunden und mehr. In einer Luftblase kommt sie wieder, sonst wacht er am Schlafplatz auf.
func _atem() -> void:
	var gebiet: Gebiet = await _p._oeffne("versunken")
	var er := gebiet.hauptperson
	for f in gebiet.get_tree().get_nodes_in_group("jagt"):
		f.set("pause", true)
	await _stelle(gebiet, 6896.0, 330.0)
	_p.pruefe(er.zustand == SCHWIMMT and er.luft > 0.9, "unter Wasser schwimmt er nicht: Zustand %d, Luft %.2f" % [er.zustand, er.luft])
	await _halte(gebiet, func() -> Vector2: return Vector2(6896.0, 330.0), 900)
	_p.pruefe(er.luft > 0.4 and er.luft < 0.6, "nach fünfzehn Sekunden ist die Luft bei %.2f" % er.luft)
	_p.pruefe(float(er.call("eng")) < 0.15, "die Not fängt zu früh an: %.2f" % er.call("eng"))
	# Lange bevor es zu spät ist, merkt man es: Herz, Rand, und er denkt daran.
	var gedanken := gebiet.get_node("Gedanken") as Gedanken
	await _halte(gebiet, func() -> Vector2: return Vector2(6896.0, 330.0), 360)
	_p.pruefe(float(er.call("eng")) > 0.3 and gedanken.jetzt == "luft … brauch luft", "bei Luft %.2f merkt man nichts: %.2f, „%s“" % [er.luft, er.call("eng"), gedanken.jetzt])
	await _halte(gebiet, func() -> Vector2: return Vector2(6896.0, 330.0), 360)
	_p.pruefe(er.luft > 0.0 and float(er.call("eng")) > 0.75 and gedanken.jetzt == "hoch … jetzt", "kurz vor dem Ende merkt man zu wenig: Luft %.2f, %.2f, „%s“" % [er.luft, er.call("eng"), gedanken.jetzt])
	await _halte(gebiet, func() -> Vector2: return Vector2(6896.0, 269.0), 150)
	_p.pruefe(er.luft > 0.95, "in der Blase unter dem Dach kommt er nicht zu Atem: %.2f" % er.luft)
	_p.pruefe(float(er.call("eng")) == 0.0, "oben bleibt es eng: %.2f" % er.call("eng"))
	await _halte(gebiet, func() -> Vector2: return Vector2(6896.0, 330.0), 2400, func() -> bool: return er.global_position.distance_to(Vector2(6896.0, 330.0)) > 60.0)
	await _p._bilder(600)
	_p.pruefe(er.zustand != SCHWIMMT and er.luft > 0.5 and er.is_visible_in_tree(), "ohne Luft wacht er nicht wieder auf: Zustand %d bei %s, Luft %.2f, sichtbar %s" % [er.zustand, er.global_position, er.luft, er.is_visible_in_tree()])
	await _p._zu(gebiet)


## Der lange Fisch nimmt, was am längsten im Wasser ist. Erst merkt er es, dann kommt er. Ein Wurf hält ihn auf.
func _langer_fisch() -> void:
	var gebiet: Gebiet = await _p._oeffne("versunken")
	var fisch := gebiet.get_node("Figuren/Fisch2") as LangerFisch
	var gebissen := [0]
	var warnte := [false]
	fisch.erwischt.connect(func(_r: float) -> void: gebissen[0] += 1)
	await _stelle(gebiet, 7160.0, 340.0)
	for z: String in ["Zug1", "Zug2"]:
		gebiet.get_node("Welt/" + z).free()
	var wann := 0
	for i in 2400:
		gebiet.hauptperson.global_position = Vector2(7160.0, 340.0)
		await _p.get_tree().physics_frame
		warnte[0] = warnte[0] or fisch.will_ihn() and fisch.was_er_tut() == "Merkt"
		if gebissen[0] > 0:
			wann = i
			break
	_p.pruefe(gebissen[0] == 1 and warnte[0], "er warnt nicht oder kommt nie: %s" % fisch.was_er_tut())
	_p.pruefe(wann > 300, "er schnappt schon nach %.1f Sekunden zu" % (wann / 60.0))
	await _p._bilder(600)
	_p.pruefe(gebiet.hauptperson.global_position.distance_to(Vector2(7160.0, 340.0)) > 200.0, "danach wacht er nicht am Schlafplatz auf")
	await _p._zu(gebiet)


## Wer mitten im Schwarm mitschwimmt, ist nicht herauszufinden. Der Schwarm bleibt dabei zusammen und kommt wirklich voran.
func _schwarm() -> void:
	var gebiet: Gebiet = await _p._oeffne("versunken")
	var fisch := gebiet.get_node("Figuren/Fisch2") as LangerFisch
	var zug := gebiet.get_node("Welt/Zug1") as Schwarm
	var gebissen := [0]
	fisch.erwischt.connect(func(_r: float) -> void: gebissen[0] += 1)
	await _stelle(gebiet, 6900.0, 330.0)
	var von := zug.mitte()
	var wollte := [0]
	await _halte(gebiet, func() -> Vector2: return zug.mitte() + Vector2(0.0, 14.0), 1080, func() -> bool:
		wollte[0] += int(fisch.will_ihn())
		return gebissen[0] > 0)
	_p.pruefe(gebissen[0] == 0 and wollte[0] < 30, "mitten im Schwarm findet ihn der Fisch: %d Bilder lang, Bisse %d" % [wollte[0], gebissen[0]])
	_p.pruefe(zug.mitte().x > von.x + 400.0, "der Schwarm zieht nicht weiter: von %d bis %d" % [von.x, zug.mitte().x])
	await _p._zu(gebiet)


## Die Räder stellen das Wasser um, und so bleibt es auch, wenn man wiederkommt.
func _wasserwerk() -> void:
	var gebiet: Gebiet = await _p._oeffne("versunken")
	var werk := gebiet.get_node("Welt/Wasserwerk") as Wasserwerk
	var vorher := [werk.wie_voll(0), werk.wie_voll(1), werk.wie_voll(2)]
	_p.pruefe(vorher.max() > 0.9 and vorher.min() < 0.1, "am Anfang steht das Wasser falsch: %s" % [vorher])
	# Das erste Rad verbindet die Schächte eins und zwei, das zweite die Schächte zwei und drei.
	for i in 2:
		var rad: Vector2 = werk.raeder[i]
		await _stelle(gebiet, rad.x, rad.y + 24.0, 40)
		await _p._druck("hochziehen")
		await _p._bilder(500)
		_p.pruefe(werk.welcher == i + 1, "Rad %d dreht nichts, er steht bei %s" % [i + 1, gebiet.hauptperson.global_position])
	_p.pruefe(werk.wie_voll(2) > 0.95, "das Rad dreht nichts: %.2f, welcher %d, er %s" % [werk.wie_voll(2), werk.welcher, gebiet.hauptperson.global_position])
	await _p._zu(gebiet)


## Der Aal im Kino hat vor seinem eigenen Schatten nichts zu fürchten, vor dem großen von ihm schon.
func _lichtspiel() -> void:
	var gebiet: Gebiet = await _p._oeffne("versunken")
	var kino := gebiet.get_node("Welt/Lichtspiel") as Lichtspiel
	await _stelle(gebiet, 4990.0, 330.0)
	_p.pruefe(kino.aal_ist() not in ["Flieht", "Weg"], "der Aal ist von selbst weg: %s" % kino.aal_ist())
	var weg := false
	for x: float in [4660.0, 4700.0, 4740.0]:
		weg = weg or await _halte(gebiet, func() -> Vector2: return Vector2(x, 266.0), 420, func() -> bool: return kino.aal_ist() in ["Flieht", "Weg"])
	_p.pruefe(weg, "sein großer Schatten vertreibt den Aal nicht: %s" % kino.aal_ist())
	await _p._zu(gebiet)


## Das Gitter bleibt zu, bis er den Schlüssel hat. Der hängt in dem Haus, in dem er bei sich wohnen würde.
func _schluessel() -> void:
	var gebiet: Gebiet = await _p._oeffne("versunken")
	var ablauf := gebiet.get_node("Ablauf") as Versunken
	var gitter := gebiet.get_node("Welt/Gitter") as StaticBody2D
	await _stelle(gebiet, gitter.global_position.x - 18.0, 170.0, 90)
	_p.pruefe(not ablauf.offen and gitter.collision_layer != 0, "das Gitter geht ohne Schlüssel auf")
	var haken := (gebiet.get_node("Welt/Schluessel") as Node2D).global_position
	await _halte(gebiet, func() -> Vector2: return haken + Vector2(-6.0, 14.0), 120, func() -> bool: return ablauf.hat_schluessel)
	_p.pruefe(ablauf.hat_schluessel and Spielstand.welt.has("tiefe/schluessel"), "in seinem Zimmer nimmt er den Schlüssel nicht")
	await _stelle(gebiet, gitter.global_position.x - 18.0, 170.0, 460)
	_p.pruefe(ablauf.offen and gitter.collision_layer == 0, "mit dem Schlüssel geht das Gitter nicht auf")
	await _p._zu(gebiet)


## Nachts glimmt das Wasser, wo er sich bewegt. Hält er still, wird es wieder dunkel. Am Tag sieht man davon nichts.
func _leuchten() -> void:
	var gebiet: Gebiet = await _p._oeffne("versunken")
	var meer := gebiet.get_node("Welt/Meeresleuchten") as Meeresleuchten
	Spielstand.uhr = 0.8
	await _stelle(gebiet, 2300.0, 320.0)
	Input.action_press("rechts")
	await _p._bilder(90)
	Input.action_release("rechts")
	_p.pruefe(meer.wie_viele() == 0, "am Tag leuchtet es: %d" % meer.wie_viele())
	Spielstand.uhr = 0.35
	await _stelle(gebiet, 2300.0, 320.0)
	Input.action_press("rechts")
	await _p._bilder(90)
	Input.action_release("rechts")
	var viele := meer.wie_viele()
	_p.pruefe(viele > 15, "nachts leuchtet es nicht, wenn er schwimmt: %d" % viele)
	await _p._zu(gebiet)


## Was am Grund lebt, merkt ihn auch, wenn er vorbeischwimmt.
func _am_grund() -> void:
	var gebiet: Gebiet = await _p._oeffne("versunken")
	for name: String in ["Krebs1", "Muschel1", "Krake", "Blume1", "Seepferd"]:
		var k := gebiet.get_node("Welt/" + name) as Kleinigkeit
		await _halte(gebiet, func() -> Vector2: return k.global_position + Vector2(0.0, -6.0), 30, func() -> bool: return k.entdeckt)
		_p.pruefe(k.entdeckt, "%s merkt ihn nicht" % name)
	await _p._zu(gebiet)
