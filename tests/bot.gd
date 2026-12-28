class_name Bot
extends Node
## Spielt mit simulierten Eingaben: läuft nach rechts, springt, duckt sich, zieht sich hoch, antwortet.
## In der Stadt schaut er sich erst links und dann rechts alles an und geht zuletzt die Treppe hoch.

## "erste", "letzte", "schweigen" oder "zufall"
var antwortart := "zufall"
var aktiv := true

var _takt := 0
var _sprung_rest := 0
var _denkpause := 0
var _ziel_zeile := -1
var _abschnitt := 0
var _bilder_davor := 0


func _physics_process(_delta: float) -> void:
	_takt += 1
	var held := get_tree().get_first_node_in_group("held") as Held
	if held == null or not aktiv:
		alles_los()
		return
	if Dialog.laeuft() and not Dialog.pausiert:
		_laufe(0)
		_setze("hochziehen", false)
		_antworten()
		return
	_setze("bestaetigen", false)
	var gebiet := held.get_node_or_null("../..") as Gebiet
	if gebiet != null and gebiet.frei:
		_stadt(gebiet, held)
		return
	_abschnitt = 0
	_setze("links", false)
	_setze("rechts", true)
	_setze("hochziehen", held.zustand == Held.HAENGT or held.zustand == Held.GEFUEHRT)
	if held.zustand != Held.FREI:
		_setze("ducken", false)
		return
	var tief_belegt := _belegt(held, -5.0, 15.0)
	var mitte_belegt := _belegt(held, -10.0, 15.0)
	var hoch_belegt := _belegt(held, -24.0, 15.0) or _belegt_ueber(held)
	_setze("ducken", hoch_belegt and not mitte_belegt)
	if held.is_on_floor() and (tief_belegt or mitte_belegt) and _sprung_rest <= -8:
		_sprung_rest = 26
	_sprung_rest -= 1
	_setze("springen", _sprung_rest > 0)


## Erst nach links bis ans Wasser, dann nach rechts bis hinter die Fundstücke, dann die Treppe hoch zur Bank.
func _stadt(gebiet: Gebiet, held: Held) -> void:
	var x := held.global_position.x
	var treppe := gebiet.get_node("Welt/Treppe") as Treppe
	var bank := gebiet.get_node("Welt/BankOben") as Node2D
	var vor := _etwas_vor_ihm(held)
	if vor != null:
		_bilder_davor += 1
		_laufe(0)
		_setze("hochziehen", vor.anlass == 2 and _takt % 30 < 2)
		return
	_bilder_davor = 0
	if _abschnitt == 0:
		_laufe(-1)
		_setze("hochziehen", false)
		if x < gebiet.links + 18.0:
			_abschnitt = 1
	elif _abschnitt == 1:
		_laufe(1)
		_setze("hochziehen", false)
		if x > 2950.0:
			_abschnitt = 2
	elif treppe.drauf:
		var da := held.global_position.distance_to(bank.global_position) < 12.0
		_laufe(0 if da else 1)
		_setze("hochziehen", da and _takt % 20 < 2)
	else:
		var weg := treppe.global_position.x - x
		_laufe(0 if absf(weg) < 8.0 and not treppe.offen else (1 if weg > -4.0 else -1))
		_setze("hochziehen", treppe.offen and absf(weg) < 12.0)


## Eine Kleinigkeit, für die er stehen bleiben oder zugreifen muss. Nach einer Weile gibt er auf.
func _etwas_vor_ihm(held: Held) -> Kleinigkeit:
	if _bilder_davor > 400 or held.zustand != Held.FREI:
		return null
	for n in get_tree().get_nodes_in_group("entdeckung"):
		var k := n as Kleinigkeit
		if k == null or k.entdeckt or k.anlass == 0:
			continue
		var weg := k.abstand()
		if absf(weg.x) < minf(k.weite - 5.0, 10.0) and absf(weg.y) < 20.0:
			return k
	return null


func _laufe(richtung: int) -> void:
	_setze("links", richtung < 0)
	_setze("rechts", richtung > 0)


## Lässt sich kurz Zeit, wählt dann nach antwortart und bestätigt.
func _antworten() -> void:
	var anzahl: int = Dialog.offene_antworten()
	_setze("auswahl_runter", false)
	_setze("bestaetigen", false)
	if anzahl == 0:
		_denkpause = 0
		_ziel_zeile = -1
		return
	if _ziel_zeile < 0:
		match antwortart:
			"erste": _ziel_zeile = 0
			"letzte": _ziel_zeile = anzahl - 2
			"schweigen": _ziel_zeile = anzahl - 1
			_: _ziel_zeile = randi() % anzahl
	_denkpause += 1
	if _denkpause < 40 or _denkpause % 8 != 0:
		return
	if Dialog.gewaehlte_zeile() == _ziel_zeile:
		_setze("bestaetigen", true)
	else:
		_setze("auswahl_runter", true)


func _belegt(held: Held, hoehe: float, weite: float) -> bool:
	var von := held.global_position + Vector2(0, hoehe)
	var frage := PhysicsRayQueryParameters2D.create(von, von + Vector2(weite, 0), 1, [held.get_rid()])
	var treffer := held.get_world_2d().direct_space_state.intersect_ray(frage)
	if treffer.is_empty():
		return false
	# Was sich noch schieben lässt, wird geschoben und nicht übersprungen.
	var last := treffer["collider"] as Schiebbar
	return (last == null or not last.frei(1.0)) and absf((treffer["normal"] as Vector2).x) > 0.75


func _belegt_ueber(held: Held) -> bool:
	if not held.geduckt:
		return false
	var von := held.global_position + Vector2(-6, -12)
	for x: float in [0.0, 6.0, 12.0]:
		var frage := PhysicsRayQueryParameters2D.create(von + Vector2(x, 0), von + Vector2(x, -15), 1, [held.get_rid()])
		if not held.get_world_2d().direct_space_state.intersect_ray(frage).is_empty():
			return true
	return false


func _setze(aktion: String, an: bool) -> void:
	if an and not Input.is_action_pressed(aktion):
		Input.action_press(aktion)
	elif not an and Input.is_action_pressed(aktion):
		Input.action_release(aktion)


func alles_los() -> void:
	for a: String in ["links", "rechts", "springen", "ducken", "hochziehen", "auswahl_runter", "bestaetigen"]:
		_setze(a, false)
