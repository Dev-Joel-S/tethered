class_name Bot
extends Node
## Spielt mit simulierten Eingaben: läuft nach rechts, springt, duckt sich, zieht sich hoch, antwortet.

## "erste", "letzte", "schweigen" oder "zufall"
var antwortart := "zufall"
var aktiv := true

var _takt := 0
var _sprung_rest := 0
var _denkpause := 0
var _ziel_zeile := -1


func _physics_process(_delta: float) -> void:
	_takt += 1
	var held := get_tree().get_first_node_in_group("held") as Held
	if held == null or not aktiv:
		alles_los()
		return
	if Dialog.laeuft() and not Dialog.pausiert:
		_setze("rechts", false)
		_antworten()
		return
	_setze("bestaetigen", false)
	_setze("rechts", true)
	var hoch := held.zustand == Held.HAENGT or held.zustand == Held.GEFUEHRT
	var treppe := get_tree().get_first_node_in_group("treppe") as Treppe
	if treppe != null and held.zustand == Held.FREI:
		var weg := treppe.global_position.x - held.global_position.x
		if treppe.offen:
			hoch = absf(weg) < 14.0 and not treppe.drauf
		elif weg < 60.0:
			# Das Törchen ist noch zu: davor warten.
			_setze("rechts", false)
	if _an_der_bank(held):
		hoch = _takt % 20 < 2
		_setze("rechts", false)
	_setze("hochziehen", hoch)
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


func _an_der_bank(held: Held) -> bool:
	var bank := held.get_node_or_null("../../Welt/BankOben") as Node2D
	return bank != null and held.global_position.distance_to(bank.global_position) < 12.0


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
