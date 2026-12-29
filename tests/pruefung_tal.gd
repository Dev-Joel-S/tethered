class_name PruefungTal
extends RefCounted
## Prüfungen für das grüne Tal. Laufen in pruefung.gd mit, zum Beispiel mit --nur=geschmack,kitz

var _p: Node


func _init(pruefung: Node) -> void:
	_p = pruefung


func teile() -> Dictionary:
	return {
		"friedlich": _friedlich, "geschmack": _geschmack, "kitz": _kitz, "kitz_spielt": _kitz_spielt, "klangsteine": _klangsteine,
		"falter": _falter, "bleiben": _bleiben, "weitergehen": _weitergehen,
	}


func _tippe(bilder := 80) -> void:
	Input.action_press("hochziehen")
	await _p._bilder(5)
	Input.action_release("hochziehen")
	await _p._bilder(bilder)


## Hier jagt nichts, und der Weg nach oben ist immer offen.
func _friedlich() -> void:
	var gebiet: Gebiet = await _p._oeffne("tal")
	_p.pruefe(_p.get_tree().get_nodes_in_group("jagt").is_empty(), "im Tal jagt etwas")
	_p.pruefe(gebiet.danach == "ende", "nach oben geht es nach %s" % gebiet.danach)
	await _p._zu(gebiet)


## Der erste Bissen ist der beste. Vom selben wird es weniger, etwas anderes schmeckt wieder besser.
func _geschmack() -> void:
	var gebiet: Gebiet = await _p._oeffne("tal")
	var ablauf := gebiet.get_node("Ablauf") as Tal
	var werte: Array[float] = []
	for x: float in [1420.0, 1420.0, 1420.0, 1800.0]:
		var baum: Obstbaum
		for b in _p.get_tree().get_nodes_in_group("obstbaum"):
			if absf((b as Obstbaum).global_position.x - x) < 5.0:
				baum = b
		await _p._stelle(gebiet.hauptperson, x, baum.global_position.y - 2.0)
		await _tippe()
		var liegt: float = baum.liegt_bei()
		_p.pruefe(liegt > 0.0, "beim Schütteln fällt nichts herunter")
		await _p._stelle(gebiet.hauptperson, liegt, baum.global_position.y - 6.0)
		Input.action_press("hochziehen")
		var bestes := 0.0
		for i in 90:
			await _p.get_tree().physics_frame
			if i == 5:
				Input.action_release("hochziehen")
			bestes = maxf(bestes, ablauf.schmeckt)
		werte.append(bestes)
	_p.pruefe(werte[0] > 0.95 and werte[1] < 0.7 and werte[2] < werte[1], "es wird nicht weniger: %s" % [werte])
	_p.pruefe(werte[3] > werte[2] and werte[3] < 0.95, "etwas anderes hilft nicht: %s" % [werte])
	var satt := ablauf.satt.x
	(gebiet.get_node("Tageslauf") as Tageslauf).neuer_tag.emit()
	_p.pruefe(ablauf.satt.x < satt and ablauf.satt.x > 0.5, "am nächsten Tag ist es wieder wie neu: %.2f" % ablauf.satt.x)
	await _p._zu(gebiet)


func _retten(gebiet: Gebiet) -> Kitz:
	var kitz := gebiet.get_node("Figuren/Kitz") as Kitz
	await _p._stelle(gebiet.hauptperson, 2226.0, 236.0)
	await _tippe()
	_p.pruefe(kitz.traegt, "er nimmt den Ast nicht")
	await _p._stelle(gebiet.hauptperson, 2366.0, 237.0)
	await _tippe(200)
	return kitz


## Ohne den Ast kommt das Zicklein nicht heraus. Danach läuft es ihm nach, aber nicht den Berg hinauf.
func _kitz() -> void:
	var gebiet: Gebiet = await _p._oeffne("tal")
	var kitz := gebiet.get_node("Figuren/Kitz") as Kitz
	await _p._stelle(gebiet.hauptperson, 2340.0, 237.0)
	await _p._bilder(300)
	_p.pruefe(kitz.was() == &"Unten" and kitz.global_position.y > 270.0, "es kommt allein heraus")
	await _retten(gebiet)
	_p.pruefe(kitz.was() == &"Folgt", "der Ast hilft ihm nicht: %s" % kitz.was())
	await _p._stelle(gebiet.hauptperson, 2700.0, 235.0)
	await _p._bilder(240)
	_p.pruefe(kitz.global_position.distance_to(gebiet.hauptperson.global_position) < 80.0, "es läuft ihm nicht nach")
	for x: float in [2340.0, 2620.0, 2200.0, 2800.0]:
		await _p._stelle(gebiet.hauptperson, x, 235.0)
		await _p._bilder(200)
		_p.pruefe(absf(kitz.global_position.y - gebiet.hauptperson.global_position.y) < 14.0, "bei %.0f steckt es in der Erde: %s" % [x, kitz.global_position])
	kitz.gespielt = true
	kitz.global_position = Vector2(7010.0, 204.0)
	await _p._stelle(gebiet.hauptperson, 7060.0, 200.0)
	await _p._bilder(20)
	await _p._stelle(gebiet.hauptperson, 7400.0, 100.0)
	await _p._bilder(300)
	_p.pruefe(kitz.was() == &"Bleibt" and kitz.global_position.x < 7045.0, "es geht mit nach oben: %s bei %.0f" % [kitz.was(), kitz.global_position.x])
	await _p._zu(gebiet)


## Es versteckt sich dreimal, und wer davorsteht, hat es gefunden.
func _kitz_spielt() -> void:
	var gebiet: Gebiet = await _p._oeffne("tal")
	var kitz := await _retten(gebiet)
	await _p._stelle(gebiet.hauptperson, 6010.0, 226.0)
	kitz.global_position = Vector2(5985.0, 226.0)
	var gefunden := {}
	for i in 60 * 40:
		await _p.get_tree().physics_frame
		if String(kitz.was()).begins_with("Versteckt"):
			gefunden[kitz.was()] = true
			gebiet.hauptperson.global_position.x = move_toward(gebiet.hauptperson.global_position.x, kitz.global_position.x, 1.2)
		if kitz.gespielt:
			break
	_p.pruefe(kitz.gespielt and gefunden.size() >= 3, "gefunden: %s, zuletzt %s" % [gefunden.keys(), kitz.was()])
	await _p._zu(gebiet)


## Was er auf den Steinen spielt, kommt zurück. Bleibt er nicht stehen, kommt nichts.
func _klangsteine() -> void:
	var gebiet: Gebiet = await _p._oeffne("tal")
	var steine := gebiet.get_node("Welt/Klangsteine") as Klangsteine
	for i: int in [0, 2, 1]:
		var ort: Vector2 = steine.steine[i]
		await _p._stelle(gebiet.hauptperson, ort.x, ort.y - 2.0)
		await _p._bilder(20)
	_p.pruefe(steine.antworten == 0, "es antwortet, solange er noch spielt")
	await _p._bilder(60 * 5)
	_p.pruefe(steine.antworten == 1, "es kommt nichts zurück: %d" % steine.antworten)
	await _p._zu(gebiet)


## Wer still steht, bekommt Besuch. Wer losläuft, ist wieder allein.
func _falter() -> void:
	var gebiet: Gebiet = await _p._oeffne("tal")
	var falter: Schmetterlinge
	for n in gebiet.get_node("Welt").get_children():
		if n is Schmetterlinge:
			falter = n
			break
	await _p._stelle(gebiet.hauptperson, falter.global_position.x, falter.global_position.y + 5.0)
	await _p._bilder(60 * 8)
	_p.pruefe(falter.sitzen() >= 3, "nach acht Sekunden sitzen erst %d" % falter.sitzen())
	await _p._halte("rechts", 40)
	_p.pruefe(falter.sitzen() == 0, "beim Laufen bleiben sie sitzen")
	await _p._zu(gebiet)


## Drei Nächte hintereinander, dann ist er geblieben. Zwei reichen nicht.
func _bleiben() -> void:
	var gebiet: Gebiet = await _p._oeffne("tal")
	var ablauf := gebiet.get_node("Ablauf") as Tal
	var wohin := [""]
	gebiet.weiter.connect(func(n: String, _f: Color, _r: float, _h: float) -> void: wohin[0] = n)
	await _p._stelle(gebiet.hauptperson, 4092.0, 226.0)
	var lauf := gebiet.get_node("Tageslauf") as Tageslauf
	lauf.neuer_tag.emit()
	lauf.neuer_tag.emit()
	await _p._bilder(120)
	_p.pruefe(ablauf.naechte == 2 and not ablauf.bleibt and gebiet.hauptperson.steuerbar, "nach zwei Nächten ist es schon entschieden")
	lauf.neuer_tag.emit()
	for i in 60 * 60:
		await _p.get_tree().physics_frame
		if wohin[0] != "":
			break
	_p.pruefe(ablauf.bleibt and wohin[0] == "bleiben", "nach drei Nächten passiert: %s" % wohin[0])
	_p.pruefe(Spielstand.uhr > 0.7 and Spielstand.uhr < 1.0, "der letzte Tag ist dunkel: %.2f" % Spielstand.uhr)
	await _p._zu(gebiet)


## Wer oben über den Wolken schläft, ist weitergegangen. Und zugewachsen ist der Weg nie.
func _weitergehen() -> void:
	var gebiet: Gebiet = await _p._oeffne("tal")
	var ablauf := gebiet.get_node("Ablauf") as Tal
	var lauf := gebiet.get_node("Tageslauf") as Tageslauf
	lauf.neuer_tag.emit()
	lauf.neuer_tag.emit()
	await _p._stelle(gebiet.hauptperson, 7060.0, 198.0)
	await _p._halte("rechts", 60 * 5)
	_p.pruefe(gebiet.hauptperson.global_position.x > 7420.0, "er kommt nicht mehr hinauf: x=%.0f" % gebiet.hauptperson.global_position.x)
	await _p._stelle(gebiet.hauptperson, 8880.0, -288.0)
	lauf.neuer_tag.emit()
	await _p._bilder(60)
	_p.pruefe(ablauf.naechte == 0 and not ablauf.bleibt, "oben zählt die Nacht noch fürs Tal")
	await _p._zu(gebiet)
